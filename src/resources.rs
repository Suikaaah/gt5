use crate::map_err_anyhow::MapErrAnyhow;
use anyhow::Result;
use sdl2::ttf::{Font, Sdl2TtfContext};
use std::path::Path;

pub struct Resources {
    ttf: Sdl2TtfContext,
}

pub struct Fonts<'resources> {
    pub regular: Font<'resources, 'static>,
}

impl Resources {
    const FONT: &str = "CascadiaMono.ttf";
    const REGULAR: u16 = 42;

    pub fn new() -> Result<Self> {
        let ttf = sdl2::ttf::init().map_err_anyhow()?;

        Ok(Self { ttf })
    }

    pub fn load_fonts(&self) -> Result<Fonts<'_>> {
        Ok(Fonts {
            regular: self.load_font(Self::FONT, Self::REGULAR)?,
        })
    }

    fn load_font<P>(&self, path: P, point_size: u16) -> Result<Font<'_, 'static>>
    where
        P: AsRef<Path>,
    {
        self.ttf.load_font(path, point_size).map_err_anyhow()
    }
}
