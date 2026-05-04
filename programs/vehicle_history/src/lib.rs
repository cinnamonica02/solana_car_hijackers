use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;
use state::AuthorityType;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod vehicle_history {
    use super::*;

    /// One-time setup: creates the Registry singleton with the deployer as admin.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    /// Admin-only: registers an institution as a trusted authority.
    pub fn register_authority(
        ctx: Context<RegisterAuthority>,
        name: String,
        authority_type: AuthorityType,
        country: String,
    ) -> Result<()> {
        instructions::register_authority::handler(ctx, name, authority_type, country)
    }

    /// Admin-only: deactivates an authority. Past events are preserved.
    pub fn revoke_authority(ctx: Context<RevokeAuthority>) -> Result<()> {
        instructions::revoke_authority::handler(ctx)
    }

    /// Manufacturer-only: mints the vehicle passport NFT at production time.
    pub fn mint_vehicle_passport(
        ctx: Context<MintVehiclePassport>,
        params: MintVehiclePassportParams,
    ) -> Result<()> {
        instructions::mint_vehicle_passport::handler(ctx, params)
    }

    /// Any active authority: appends an immutable event to the vehicle's history.
    pub fn write_event(ctx: Context<WriteEvent>, params: WriteEventParams) -> Result<()> {
        instructions::write_event::handler(ctx, params)
    }
}
