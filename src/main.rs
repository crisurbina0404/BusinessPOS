mod app;
mod db;
mod domain;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::run()
}
