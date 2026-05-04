use anchor_lang::prelude::*;
use crate::{
    errors::VehicleHistoryError,
    state::{Authority, EventTypeKind, Vehicle, VehicleEvent},
};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct WriteEventParams {
    pub event_kind: EventTypeKind,
    pub mileage: Option<u64>,
    pub data_hash: [u8; 32],
    pub arweave_tx_id: Option<String>,
}

#[derive(Accounts)]
#[instruction(params: WriteEventParams)]
pub struct WriteEvent<'info> {
    #[account(
        mut,
        seeds = [b"vehicle", vehicle.vin.as_bytes()],
        bump = vehicle.bump,
    )]
    pub vehicle: Account<'info, Vehicle>,

    #[account(
        mut,
        seeds = [b"authority", authority.wallet.as_ref()],
        bump = authority.bump,
        constraint = authority.active @ VehicleHistoryError::AuthorityInactive,
        constraint = authority.wallet == signer.key() @ VehicleHistoryError::Unauthorized,
    )]
    pub authority: Account<'info, Authority>,

    #[account(
        init,
        payer = signer,
        space = VehicleEvent::SPACE,
        seeds = [b"event", vehicle.key().as_ref(), &vehicle.event_count.to_le_bytes()],
        bump,
    )]
    pub event: Account<'info, VehicleEvent>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<WriteEvent>, params: WriteEventParams) -> Result<()> {
    if let Some(new_mileage) = params.mileage {
        require!(
            new_mileage >= ctx.accounts.vehicle.last_mileage,
            VehicleHistoryError::MileageRollback
        );
    }

    if let Some(ref tx_id) = params.arweave_tx_id {
        require!(
            tx_id.len() <= VehicleEvent::MAX_ARWEAVE_TX_LEN,
            VehicleHistoryError::StringTooLong
        );
    }

    let vehicle = &mut ctx.accounts.vehicle;
    let event_index = vehicle.event_count;

    let event = &mut ctx.accounts.event;
    event.vin = vehicle.vin.clone();
    event.event_kind = params.event_kind;
    event.authority = ctx.accounts.signer.key();
    event.timestamp = Clock::get()?.unix_timestamp;
    event.mileage = params.mileage;
    event.data_hash = params.data_hash;
    event.arweave_tx_id = params.arweave_tx_id;
    event.event_index = event_index;
    event.bump = ctx.bumps.event;

    if let Some(new_mileage) = event.mileage {
        vehicle.last_mileage = new_mileage;
    }
    vehicle.event_count += 1;
    ctx.accounts.authority.events_written += 1;

    Ok(())
}
