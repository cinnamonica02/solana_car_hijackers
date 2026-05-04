use anchor_lang::prelude::*;

#[account]
pub struct Registry {
    pub admin: Pubkey,
    pub authority_count: u32,
    pub vehicle_count: u32,
    pub bump: u8,
}

impl Registry {
    pub const SPACE: usize = 8 + 32 + 4 + 4 + 1;
}
