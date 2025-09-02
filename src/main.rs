mod engine;
mod io;
mod map_err_anyhow;
mod resources;
mod state;

fn detail() -> anyhow::Result<()> {
    use {engine::Engine, resources::Resources, state::State};

    let mut state = State::new(io::get_process("rpcs3.exe")?)?;
    let mut engine = Engine::new()?;
    let resources = Resources::new()?;
    let fonts = resources.load_fonts()?;

    'main_loop: loop {
        while let Some(event) = engine.poll_event() {
            use sdl2::event::Event;

            if let Event::Quit { .. } = event {
                break 'main_loop;
            }
        }

        state.step()?;
        engine.draw(&state, &fonts)?;
        Engine::sleep();
    }

    Ok(())
}

fn main() {
    if let Err(e) = detail() {
        io::message_box(format!("Reason: {e}"), "Program terminated")
            .expect("failed to show message box");
    }
}
