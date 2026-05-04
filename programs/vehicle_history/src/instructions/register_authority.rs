use anchor_lang::prelude::*;
use crate::{
    errors::VehicleHistoryError,
    state::{Authority, AuthorityType, Registry},
};

#[derive(Accounts)]
#[instruction(name: String, authority_type: AuthorityType, country: String)]
pub struct RegisterAuthority<'info> {
    #[account(
        mut,
        seeds = [b"registry"],
        bump = registry.bump,
        constraint = registry.admin == admin.key() @ VehicleHistoryError::NotAdmin,
    )]
    pub registry: Account<'info, Registry>,

    #[account(
        init,
        payer = admin,
        space = Authority::SPACE,
        seeds = [b"authority", authority_wallet.key().as_ref()],
        bump,
    )]
    pub authority: Account<'info, Authority>,

    /// CHECK: wallet of the institution being registered — no ownership check needed
    pub authority_wallet: UncheckedAccount<'info>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<RegisterAuthority>,
    name: String,
    authority_type: AuthorityType,
    country: String,
) -> Result<()> {
    require!(name.len() <= Authority::MAX_NAME_LEN, VehicleHistoryError::StringTooLong);
    require!(country.len() <= Authority::MAX_COUNTRY_LEN, VehicleHistoryError::StringTooLong);

    let authority = &mut ctx.accounts.authority;
    authority.wallet = ctx.accounts.authority_wallet.key();
    authority.authority_type = authority_type;
    authority.name = name;
    authority.country = country;
    authority.active = true;
    authority.events_written = 0;
    authority.registered_at = Clock::get()?.unix_timestamp;
    authority.bump = ctx.bumps.authority;

    ctx.accounts.registry.authority_count += 1;

    Ok(())
}
