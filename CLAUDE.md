# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A public, tamper-proof **vehicle history registry** on Solana. When a car is manufactured, the OEM mints a **Vehicle NFT** (the car's digital passport). From that moment, authorized institutions add events to it — inspections, accidents, insurance claims, repairs, ownership transfers. Anyone can look up a VIN (or scan a QR code on the car) and see the full, immutable history. An AI layer reads the on-chain facts and generates a plain-language fraud analysis and trust score.

Direct competitors: carVertical, AutoDNA, CARFAX Europe (all centralized, per-country, retroactive). Differentiator: neutral, multi-country, NFT-native from manufacture, publicly auditable, on Solana.

## Architecture

```
[Institutions]  →  Writer portal (Next.js + Wallet Adapter)
                        |  sign transaction
                        v
              [Anchor Program on Solana]
                  Vehicle account  (one per VIN)
                  Authority account (one per institution)
                  VehicleEvent account (compressed Merkle tree)
                        |
              [Arweave via Irys SDK]  ←  photos & documents
              [Helius DAS API]        ←  fast public reads

[Anyone]  →  Public lookup (Next.js, no wallet)
                        |  VIN search
                        v
              [Python AI Engine]  →  reads event history → VehicleRiskReport
                  trust score, anomaly flags, plain-language summary
```

No traditional backend database — the blockchain is the database. Helius indexes events for fast reads; the AI engine is a read-only layer on top.

## On-Chain Data Model

**`Vehicle`** — the NFT passport, minted once by the manufacturer at production
```
vin: String (17 chars)
make: String
model: String
year: u16
color: String
engine_type: String          ← Hybrid | Electric | Petrol | Diesel
equipment_package: String
country_of_production: String
last_mileage: u64            ← anti-rollback: new mileage events must be >= this
event_count: u32
minted_at: i64
nft_mint: Pubkey             ← Metaplex NFT mint address
```

**`Authority`** — one per institution, managed by admin multi-sig
```
wallet: Pubkey
authority_type: AuthorityType
country: String
name: String
active: bool
events_written: u32
```

`AuthorityType` variants:
```
Manufacturer | Police | Inspection | Registration | Insurer
Customs | OEM | Dealer | LeasingCompany | Telematics
```

**`VehicleEvent`** — one per event, stored as compressed leaf (Bubblegum Merkle tree)
```
vin: String
event_type: EventType
authority: Pubkey
timestamp: i64
mileage: Option<u64>
data_hash: [u8; 32]          ← SHA-256 of full event JSON
arweave_tx_id: Option<String>
```

**`EventType` variants** (MVP: Inspection + MileageReading; v2: rest)
```
Inspection      { result: PassFail, defects: String }
MileageReading  { source: Manual | Automatic }   ← Automatic = car telematics
Accident        { severity: Severity, damaged_areas: String, claim_id: String }
InsuranceClaim  { claim_type: String, damage_value_eur: u32, status: String }
Repair          { parts_replaced: String, workshop: String }
OwnershipTransfer { prev_owner_hash: [u8;32], new_owner_hash: [u8;32] }
Theft           { status: TheftStatus }
Import          { country_of_origin: String, original_mileage: u64 }
Leasing         { company_hash: [u8;32], start_date: i64, end_date: Option<i64> }
```

## Anchor Program Instructions

```
register_authority(name, authority_type, country)            ← admin only
revoke_authority(authority_pubkey)                            ← admin only
mint_vehicle_passport(vin, make, model, year, color, ...)    ← Manufacturer only, once per VIN
write_event(vin, event_type, mileage, data_hash, arweave_tx_id)  ← any active authority
```

Authorization enforced at program level (not UI). Mileage anti-rollback enforced on-chain. Only `AuthorityType::Manufacturer` can call `mint_vehicle_passport`.

## AI Layer — VehicleRiskReport

The Python AI engine reads a vehicle's full event history (fetched via Helius) and returns:

```
trust_score: int (0–100, higher = more trustworthy)
risk_level: "low" | "medium" | "high"
anomalies: list[str]     ← e.g. "Mileage dropped from 187k (2020) to 91k (2022) — likely rollback"
summary: str             ← plain-language paragraph shown on public lookup page
mileage_rollback_risk: bool
```

Displayed on the public lookup page alongside the raw event timeline. Not written on-chain.

Mileage rollback detection is a first-class feature: the AI flags any sequence where a later mileage reading is lower than a prior verified reading, and surfaces it prominently in the UI.

## Component Layout

```
solana_hckth_pj/
├── Dockerfile             ← builds Python AI engine
├── compose.dev.yml        ← dev compose (AI engine with hot-reload)
├── .env.example
├── CLAUDE.md
├── PROJECT_OVERVIEW.md
│
├── programs/              ← Anchor program (Rust)
│   └── vehicle_history/
│       └── src/
│           ├── lib.rs
│           ├── state/
│           └── instructions/
│
├── tests/                 ← Anchor TypeScript integration tests
│
├── app/                   ← Next.js 14 frontend
│   ├── (public)/          ← VIN lookup, no wallet required
│   ├── (writer)/          ← institution portal, wallet required
│   └── (admin)/           ← authority management
│
└── ai_engine/             ← Python AI fraud analysis
    ├── pyproject.toml
    ├── models.py           ← VehicleRiskReport Pydantic schema
    ├── analyzer.py         ← LLM analysis of event history
    ├── main.py             ← FastAPI: POST /analyze, GET /health
    └── tests/
```

## Development Commands

### Anchor Program (`programs/`)

```bash
anchor build
anchor test                          # localnet + TypeScript tests
anchor deploy --provider.cluster devnet
```

### Next.js Frontend (`app/`)

```bash
npm install
npm run dev                          # http://localhost:3000
npm run build
npm test
```

### Python AI Engine (`ai_engine/`)

```bash
cd ai_engine
uv sync
uv run uvicorn main:app --reload     # http://localhost:8000
uv run pytest
```

### Docker (AI engine only)

```bash
docker compose -f compose.dev.yml up
```

## Key External Integrations

| Integration | Purpose | Env var |
|---|---|---|
| Helius | Solana RPC + DAS API for fast event reads | `HELIUS_API_KEY` |
| Arweave / Irys SDK | Permanent photo & document storage | `ARWEAVE_WALLET_PATH` |
| OpenAI / Gemini | LLM for fraud analysis + summary | `OPENAI_API_KEY` / `GEMINI_API_KEY` |
| Solana Pay | Paid PDF export (~1 EUR in USDC) | — |
| Solana Wallet Adapter | Writer portal wallet login | — |

## Buyer Flow (public, no wallet)

1. Enter VIN on `vehiclehistory.xyz` **or** scan QR code on the physical car
2. See vehicle passport: make/model/year/color/engine, factory spec
3. See AI risk summary + trust score + mileage rollback warning (if any)
4. Scroll full event timeline: each event shows type, date, mileage, authority icon
5. Click event → expanded view with photos, documents, integrity hash verification

## MVP Scope

1. Anchor program on devnet: `mint_vehicle_passport`, `write_event`, `register_authority`, `revoke_authority`
2. Two event types: **Inspection** and **MileageReading** (manual + automatic)
3. Public lookup page: VIN search + QR code + event timeline + AI risk summary + mileage rollback warning
4. Writer portal: wallet login + event submission forms
5. Photo upload to Arweave with on-chain hash anchoring
6. Anti-rollback mileage enforced on-chain
7. Manufacturer mints Vehicle NFT passport at registration

## Privacy Rules

- VINs are public — safe to store on-chain
- Personal owner data never goes on-chain — at most a hash
- Photos: writers responsible for redacting plates/faces before upload
- GDPR erasure: delete Arweave content — on-chain hash becomes meaningless without source
