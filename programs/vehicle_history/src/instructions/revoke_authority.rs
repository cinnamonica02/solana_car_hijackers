use anchor_lang::prelude::*;
use crate::{
    errors::VehicleHistoryError,
    state::{Authority, Registry},
};

#[derive(Accounts)]
pub struct RevokeAuthority<'info> {
    #[account(
        seeds = [b"registry"],
        bump = registry.bump,
        constraint = registry.admin == admin.key() @ VehicleHistoryError::NotAdmin,
    )]
    pub registry: Account<'info, Registry>,

    #[account(
        mut,
        seeds = [b"authority", authority.wallet.as_ref()],
        bump = authority.bump,
    )]
    pub authority: Account<'info, Authority>,

    pub admin: Signer<'info>,
}

pub fn handler(ctx: Context<RevokeAuthority>) -> Result<()> {
    ctx.accounts.authority.active = false;
    Ok(())
}
