use anchor_lang::prelude::*;

#[account]
pub struct Vehicle {
    pub vin: String,
    pub make: String,
    pub model: String,
    pub year: u16,
    pub color: String,
    pub engine_type: String,
    pub equipment_package: String,
    pub country_of_production: String,
    pub last_mileage: u64,
    pub event_count: u32,
    pub manufacturer: Pubkey,
    pub minted_at: i64,
    pub bump: u8,
}

impl Vehicle {
    pub const VIN_LEN: usize = 17;
    pub const MAX_MAKE_LEN: usize = 32;
    pub const MAX_MODEL_LEN: usize = 32;
    pub const MAX_COLOR_LEN: usize = 32;
    pub const MAX_ENGINE_TYPE_LEN: usize = 16;
    pub const MAX_EQUIPMENT_LEN: usize = 64;
    pub const MAX_COUNTRY_LEN: usize = 32;

    pub const SPACE: usize = 8
        + (4 + Self::VIN_LEN)
        + (4 + Self::MAX_MAKE_LEN)
        + (4 + Self::MAX_MODEL_LEN)
        + 2                                // year
        + (4 + Self::MAX_COLOR_LEN)
        + (4 + Self::MAX_ENGINE_TYPE_LEN)
        + (4 + Self::MAX_EQUIPMENT_LEN)
        + (4 + Self::MAX_COUNTRY_LEN)
        + 8                                // last_mileage
        + 4                                // event_count
        + 32                               // manufacturer
        + 8                                // minted_at
        + 1;                               // bump
}
