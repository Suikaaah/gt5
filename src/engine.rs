use crate::{map_err_anyhow::MapErrAnyhow, resources::Fonts, state::State};
use anyhow::Result;
use sdl2::{
    EventPump, Sdl, VideoSubsystem,
    event::Event,
    pixels::Color,
    rect::Rect,
    render::{BlendMode, Canvas, TextureCreator},
    surface::Surface,
    ttf::Font,
    video::{Window, WindowContext, WindowPos},
};
use std::time::Duration;

pub struct Engine {
    tex_creator: TextureCreator<WindowContext>,
    canvas: Canvas<Window>,
    _video: VideoSubsystem,
    event_pump: EventPump,
    _context: Sdl,
}

impl Engine {
    const TITLE: &str = "gt5";
    const INIT_WIDTH: u32 = 64;
    const INIT_HEIGHT: u32 = 64;
    const POLLING_RATE: Duration = Duration::from_millis(1000 / 60);
    const BACKGROUND: Color = Color::RGB(0x00, 0x00, 0x00);
    const FOREGROUND: Color = Color::RGB(0x00, 0xFF, 0x00);

    pub fn new() -> Result<Self> {
        let context = sdl2::init().map_err_anyhow()?;
        let event_pump = context.event_pump().map_err_anyhow()?;
        let video = context.video().map_err_anyhow()?;

        let mut canvas = video
            .window(Self::TITLE, Self::INIT_WIDTH, Self::INIT_HEIGHT)
            .position(510, 965)
            .borderless()
            .build()?
            .into_canvas()
            .accelerated()
            .build()?;

        canvas.set_blend_mode(BlendMode::Blend);

        let tex_creator = canvas.texture_creator();

        Ok(Self {
            tex_creator,
            canvas,
            _video: video,
            event_pump,
            _context: context,
        })
    }

    pub fn poll_event(&mut self) -> Option<Event> {
        self.event_pump.poll_event()
    }

    pub fn draw(&mut self, state: &State, fonts: &Fonts) -> Result<()> {
        self.canvas.set_draw_color(Self::BACKGROUND);
        self.canvas.clear();

        if state.window_update() {
            println!("window updated");
            let rect = state.rect();
            let window = self.canvas.window_mut();
            window.set_position(WindowPos::Positioned(rect.x), WindowPos::Positioned(rect.y));
            window.set_size(rect.w as u32, rect.h as u32)?;
        }

        self.draw_speed(state, fonts)?;
        self.canvas.present();

        Ok(())
    }

    pub fn draw_speed(&mut self, state: &State, fonts: &Fonts) -> Result<()> {
        let text = state.kmph_abs_chopped().to_string();
        let rect = state.rect();
        let pos = (rect.w / 2, rect.h / 2);

        self.draw_font_centered(&fonts.regular, text, pos, Self::FOREGROUND)
    }

    pub fn sleep() {
        std::thread::sleep(Self::POLLING_RATE);
    }

    fn draw_font_centered(
        &mut self,
        font: &Font,
        text: impl AsRef<str>,
        (x, y): (i32, i32),
        color: Color,
    ) -> Result<()> {
        let surface = font.render(text.as_ref()).blended(color)?;

        let center = (
            x - surface.width() as i32 / 2,
            y - surface.height() as i32 / 2,
        );

        self.draw_surface(surface, center)
    }

    fn draw_surface(&mut self, surface: Surface, (x, y): (i32, i32)) -> Result<()> {
        let texture = surface.as_texture(&self.tex_creator)?;

        self.canvas
            .copy(
                &texture,
                None,
                Rect::new(x, y, surface.width(), surface.height()),
            )
            .map_err_anyhow()
    }
}
