//! Hilo que lee cada cierto tiempo y guarda lo último para quien lo pida.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use dokka_contracts::BatteryStatus;
use dokka_model::DeviceBattery;

use crate::reading::{Level, Reading};
use crate::{receivers, standard};

const INTERVAL: Duration = Duration::from_secs(5 * 60);

enum Order {
    Refresh,
    Enabled(bool),
    Receivers(bool),
}

type Shared = Arc<Mutex<Vec<DeviceBattery>>>;

/// Lector de baterías. Nace apagado: no consulta nada hasta `set_enabled`.
pub struct WindowsBatteries {
    orders: Option<Sender<Order>>,
    latest: Shared,
}

impl Default for WindowsBatteries {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsBatteries {
    pub fn new() -> Self {
        let (orders, inbox) = channel();
        let latest = Shared::default();
        let shared = Arc::clone(&latest);
        let started = thread::Builder::new()
            .name("dokka-battery".into())
            .spawn(move || run(&inbox, &shared));
        let orders = match started {
            Ok(_) => Some(orders),
            Err(error) => {
                eprintln!("Dokka no pudo iniciar la lectura de baterías: {error}");
                None
            }
        };
        Self { orders, latest }
    }

    fn send(&self, order: Order) {
        if let Some(orders) = &self.orders {
            // Si el hilo murió, la lista se queda con su último dato.
            let _ = orders.send(order);
        }
    }
}

impl BatteryStatus for WindowsBatteries {
    fn batteries(&self) -> Vec<DeviceBattery> {
        self.latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn request_refresh(&self) {
        self.send(Order::Refresh);
    }

    fn set_enabled(&self, enabled: bool) {
        self.send(Order::Enabled(enabled));
    }

    fn set_receiver_reading(&self, enabled: bool) {
        self.send(Order::Receivers(enabled));
    }
}

fn run(inbox: &Receiver<Order>, shared: &Shared) {
    let mut enabled = false;
    let mut usb = true;
    // Último nivel que contestó cada aparato y cuándo.
    let mut known: HashMap<String, (Level, Instant)> = HashMap::new();
    loop {
        let first = match inbox.recv_timeout(INTERVAL) {
            Ok(order) => Some(order),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // Las órdenes acumuladas se atienden con una sola lectura. Repetir un
        // interruptor sin cambiarlo no vuelve a consultar a los aparatos: las
        // preferencias se reaplican con cada ajuste, aunque no sea de batería.
        let mut read_now = first.is_none();
        for order in first.into_iter().chain(inbox.try_iter()) {
            match order {
                Order::Refresh => read_now = true,
                Order::Enabled(value) => {
                    read_now |= value != enabled;
                    enabled = value;
                }
                Order::Receivers(value) => {
                    read_now |= value != usb;
                    usb = value;
                }
            }
        }
        if !read_now {
            continue;
        }
        let list = if enabled {
            let mut readings = standard::read();
            if usb {
                readings.extend(receivers::read());
            }
            merge(readings, &mut known)
        } else {
            Vec::new()
        };
        *shared.lock().unwrap_or_else(PoisonError::into_inner) = list;
    }
}

fn merge(
    readings: Vec<Reading>,
    known: &mut HashMap<String, (Level, Instant)>,
) -> Vec<DeviceBattery> {
    let now = Instant::now();
    readings
        .into_iter()
        .filter_map(|reading| {
            let (level, stale_minutes) = match reading.level {
                Some(level) => {
                    known.insert(reading.id.clone(), (level, now));
                    (level, None)
                }
                None => {
                    let (level, when) = *known.get(&reading.id)?;
                    let minutes = now.duration_since(when).as_secs() / 60;
                    (level, Some(u32::try_from(minutes).unwrap_or(u32::MAX)))
                }
            };
            Some(DeviceBattery {
                id: reading.id,
                name: reading.name,
                kind: reading.kind,
                percent: level.percent.min(100),
                charging: level.charging,
                stale_minutes,
            })
        })
        .collect()
}
