mod detail;
mod key;

use crate::io;
use anyhow::Result;
use detail::Detail;
use key::Keys;
use sdl2::rect::Rect;
use windows::Win32::Foundation::HANDLE;

pub struct State {
    process: HANDLE,
    speed: f32,
    detail: Detail,
    first_step: bool,
    window_update: bool,
    pub keys: Keys,
}

impl State {
    const ADDR_SPEED: u64 = 0x34231E054;

    pub fn new(process_id: u32) -> Result<Self> {
        let process = io::open_process(process_id)?;

        Ok(Self {
            process,
            speed: 0.,
            detail: Detail::Center,
            first_step: true,
            window_update: false,
            keys: Keys::new(),
        })
    }

    pub fn step(&mut self) -> Result<()> {
        self.on_step();

        if self.keys.switch.is_pressed() {
            self.switch();
            self.window_update = true;
        }

        self.speed = io::read_f32_be(self.process, Self::ADDR_SPEED)?;

        Ok(())
    }

    pub const fn kmph_abs_chopped(&self) -> i32 {
        (self.speed * 3.6).abs() as i32
    }

    pub fn rect(&self) -> Rect {
        let (x, y) = self.detail.position();
        let (w, h) = self.detail.dimension();
        Rect::new(x, y, w, h)
    }

    pub const fn window_update(&self) -> bool {
        self.window_update
    }

    fn on_step(&mut self) {
        self.window_update = self.first_step;
        self.first_step = false;
        self.keys.switch.update();
    }

    const fn switch(&mut self) {
        self.detail = self.detail.switch();
    }
}
