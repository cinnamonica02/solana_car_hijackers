use anchor_lang::prelude::*;

#[error_code]
pub enum VehicleHistoryError {
    #[msg("Caller is not the registry admin")]
    NotAdmin,
    #[msg("Authority wallet does not match the transaction signer")]
    Unauthorized,
    #[msg("Authority has been revoked")]
    AuthorityInactive,
    #[msg("Only Manufacturer authorities can mint vehicle passports")]
    NotManufacturer,
    #[msg("New mileage cannot be lower than the last recorded mileage")]
    MileageRollback,
    #[msg("VIN must be exactly 17 characters")]
    InvalidVin,
    #[msg("Field exceeds maximum allowed length")]
    StringTooLong,
}
