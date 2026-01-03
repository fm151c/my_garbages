// TODO: change this to a macro
pub fn report_error(msg: &str, err: impl std::error::Error) -> ! {
    log::error!("{msg}:{err}");
    std::process::exit(1);
}

// pub fn report_none(msg: &str) -> ! {
//     log::error!("{msg}");
//     std::process::exit(1);
// }
