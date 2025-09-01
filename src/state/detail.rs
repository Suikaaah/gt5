pub enum Detail {
    Center,
    Side,
}

impl Detail {
    pub const fn position(&self) -> (i32, i32) {
        match self {
            Self::Center => (908, 933),
            Self::Side => (512, 965),
        }
    }

    pub const fn dimension(&self) -> (u32, u32) {
        (103, 42)
    }

    pub const fn switch(&self) -> Self {
        match self {
            Self::Center => Self::Side,
            Self::Side => Self::Center,
        }
    }
}
