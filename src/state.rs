use crate::io;
use anyhow::Result;
use windows::Win32::Foundation::HANDLE;

pub struct State {
    process: HANDLE,
    speed: f32,
}

impl State {
    const ADDR_SPEED: u64 = 0x342447AA4;

    pub fn new(process_id: u32) -> Result<Self> {
        let process = io::open_process(process_id)?;

        dbg!(process);

        Ok(Self { process, speed: 0. })
    }

    pub fn step(&mut self) -> Result<()> {
        self.speed = io::read_f32_be(self.process, Self::ADDR_SPEED)?;

        Ok(())
    }

    pub const fn kmph_abs_chopped(&self) -> i32 {
        (self.speed * 3.6).abs() as i32
    }
}
