// command line (m_argv.c)
use std::sync::OnceLock;

static ARGS: OnceLock<Vec<String>> = OnceLock::new();

pub fn init(args: Vec<String>) {
    let _ = ARGS.set(args);
}
pub fn args() -> &'static [String] {
    ARGS.get().map(|v| v.as_slice()).unwrap_or(&[])
}
/// index of the parameter (case-insensitive)
pub fn check_parm(p: &str) -> Option<usize> {
    args().iter().enumerate().skip(1).find(|(_, a)| a.eq_ignore_ascii_case(p)).map(|(i, _)| i)
}
pub fn parm_value(p: &str) -> Option<&'static str> {
    let i = check_parm(p)?;
    args().get(i + 1).map(|s| s.as_str())
}
pub fn parm_values(p: &str) -> Vec<&'static str> {
    let Some(i) = check_parm(p) else { return vec![] };
    args()[i + 1..].iter().take_while(|a| !a.starts_with('-')).map(|s| s.as_str()).collect()
}
