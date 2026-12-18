mod driver;
mod audio;
mod game;
mod render;
mod window;

fn main() {
    let args = match game::flow::Args::new(std::env::args().skip(1).collect()) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };
    let code = if args.has("-headless") { driver::run_headless(args) } else { window::run::run(args) };
    std::process::exit(code);
}
