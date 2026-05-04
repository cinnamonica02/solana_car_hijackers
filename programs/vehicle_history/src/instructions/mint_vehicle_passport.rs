use anchor_lang::prelude::*;
use crate::{
    errors::VehicleHistoryError,
    state::{Authority, AuthorityType, Vehicle},
};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct MintVehiclePassportParams {
    pub vin: String,
    pub make: String,
    pub model: String,
    pub year: u16,
    pub color: String,
    pub engine_type: String,
    pub equipment_package: String,
    pub country_of_production: String,
}

#[derive(Accounts)]
#[instruction(params: MintVehiclePassportParams)]
pub struct MintVehiclePassport<'info> {
    #[account(
        init,
        payer = signer,
        space = Vehicle::SPACE,
        seeds = [b"vehicle", params.vin.as_bytes()],
        bump,
    )]
    pub vehicle: Account<'info, Vehicle>,

    #[account(
        mut,
        seeds = [b"authority", authority.wallet.as_ref()],
        bump = authority.bump,
        constraint = authority.active @ VehicleHistoryError::AuthorityInactive,
        constraint = authority.wallet == signer.key() @ VehicleHistoryError::Unauthorized,
        constraint = authority.authority_type == AuthorityType::Manufacturer @ VehicleHistoryError::NotManufacturer,
    )]
    pub authority: Account<'info, Authority>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<MintVehiclePassport>, params: MintVehiclePassportParams) -> Result<()> {
    require!(params.vin.len() == Vehicle::VIN_LEN, VehicleHistoryError::InvalidVin);
    require!(params.make.len() <= Vehicle::MAX_MAKE_LEN, VehicleHistoryError::StringTooLong);
    require!(params.model.len() <= Vehicle::MAX_MODEL_LEN, VehicleHistoryError::StringTooLong);
    require!(params.color.len() <= Vehicle::MAX_COLOR_LEN, VehicleHistoryError::StringTooLong);
    require!(params.engine_type.len() <= Vehicle::MAX_ENGINE_TYPE_LEN, VehicleHistoryError::StringTooLong);
    require!(params.equipment_package.len() <= Vehicle::MAX_EQUIPMENT_LEN, VehicleHistoryError::StringTooLong);
    require!(params.country_of_production.len() <= Vehicle::MAX_COUNTRY_LEN, VehicleHistoryError::StringTooLong);

    let vehicle = &mut ctx.accounts.vehicle;
    vehicle.vin = params.vin;
    vehicle.make = params.make;
    vehicle.model = params.model;
    vehicle.year = params.year;
    vehicle.color = params.color;
    vehicle.engine_type = params.engine_type;
    vehicle.equipment_package = params.equipment_package;
    vehicle.country_of_production = params.country_of_production;
    vehicle.last_mileage = 0;
    vehicle.event_count = 0;
    vehicle.manufacturer = ctx.accounts.signer.key();
    vehicle.minted_at = Clock::get()?.unix_timestamp;
    vehicle.bump = ctx.bumps.vehicle;

    ctx.accounts.authority.events_written += 1;

    Ok(())
}
