//! Recorrido inicial de Dokka con WebView2 a pantalla completa.
#![allow(unsafe_code)]

mod configure;
mod host_window;
mod paths;
mod viewer;

pub use viewer::OnboardingViewer;
