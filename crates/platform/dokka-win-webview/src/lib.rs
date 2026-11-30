//! Recorrido inicial de Dokka con WebView2 a pantalla completa.
#![allow(unsafe_code)]

mod backdrop;
mod configure;
mod desktop;
mod host_window;
mod messages;
mod paths;
mod viewer;

pub use viewer::OnboardingViewer;
