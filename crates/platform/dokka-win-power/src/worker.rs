//! Hilo que lee solo cuando se le pide y guarda lo último para quien lo pida.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use dokka_contracts::EnergyStatus;
use dokka_model::{EnergyMode, EnergyState};

use crate::{energy_apps, power_mode, power_status};

enum Order {
    Refresh,
    Enabled(bool),
    SetMode(EnergyMode),
}

type Shared = Arc<Mutex<EnergyState>>;

/// Lector de energía. Nace apagado: no consulta nada hasta `set_enabled`.
pub struct WindowsEnergy {
    orders: Option<Sender<Order>>,
    latest: Shared,
}

impl Default for WindowsEnergy {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsEnergy {
    pub fn new() -> Self {
        let (orders, inbox) = channel();
        let latest = Shared::default();
        let shared = Arc::clone(&latest);
        let started = thread::Builder::new()
            .name("dokka-energy".into())
            .spawn(move || run(&inbox, &shared));
        let orders = match started {
            Ok(_) => Some(orders),
            Err(error) => {
                eprintln!("Dokka no pudo iniciar la lectura de energía: {error}");
                None
            }
        };
        Self { orders, latest }
    }

    fn send(&self, order: Order) {
        if let Some(orders) = &self.orders {
            // Si el hilo murió, el estado se queda con su último dato.
            let _ = orders.send(order);
        }
    }
}

impl EnergyStatus for WindowsEnergy {
    fn energy(&self) -> EnergyState {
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

    fn set_mode(&self, mode: EnergyMode) {
        self.send(Order::SetMode(mode));
    }
}

fn run(inbox: &Receiver<Order>, shared: &Shared) {
    let mut enabled = false;
    loop {
        let first = match inbox.recv() {
            Ok(order) => order,
            Err(_) => return,
        };
        // Las órdenes acumuladas se atienden con una sola lectura.
        let mut read_now = false;
        let mut pending_mode = None;
        for order in [first].into_iter().chain(inbox.try_iter()) {
            match order {
                Order::Refresh => read_now = true,
                Order::Enabled(value) => {
                    read_now |= value != enabled;
                    enabled = value;
                }
                Order::SetMode(mode) => pending_mode = Some(mode),
            }
        }
        if let Some(mode) = pending_mode {
            power_mode::set_mode(mode);
            // Publicación optimista: la relectura completa tarda 1 s por las apps.
            if enabled {
                shared.lock().unwrap_or_else(PoisonError::into_inner).mode = Some(mode);
            }
            // El modo recién puesto se confirma releyendo, como pide el encargo.
            read_now |= enabled;
        }
        if !enabled {
            // Apagado no se consulta nada y el estado queda en `default()`.
            *shared.lock().unwrap_or_else(PoisonError::into_inner) = EnergyState::default();
            continue;
        }
        if !read_now {
            continue;
        }
        *shared.lock().unwrap_or_else(PoisonError::into_inner) = read_all();
    }
}

/// Una pasada completa: enchufe, tiempo, modo y apps que más gastan.
fn read_all() -> EnergyState {
    let plug = power_status::read();
    let mode = power_mode::mode();
    EnergyState {
        plugged: plug.plugged,
        minutes_to_full: plug.minutes_to_full,
        mode,
        apps: energy_apps::read(plug.has_battery),
    }
}
