//! What the user can do if the dial of ASUS keeps odial from working.

use std::io;

use odial::windows::asus::ServiceState;

/// What to say, from what Windows answers about the service of ASUS. Nothing if it does not run.
pub fn warning(answer: io::Result<ServiceState>) -> Option<String> {
    // The name of the service in the program "Services". Its inner name is another one.
    const HOW: &str = "To use odial, open Services in Windows as administrator, stop \"ASUS Dial \
                       Service\", and set it to Disabled.";
    match answer {
        Ok(ServiceState::Missing | ServiceState::Stopped) => None,
        Ok(ServiceState::Active) => {
            Some(format!("odial does not react, because the dial of ASUS is on. {HOW}"))
        }
        Err(error) => Some(format!(
            "odial does not react, because Windows does not say whether the dial of ASUS is on \
             ({error}). {HOW}"
        )),
    }
}
