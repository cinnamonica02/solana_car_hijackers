# Vehicle History Registry on Solana — Project Overview

## Mission

Build a **public, tamper-proof vehicle history registry** on the Solana blockchain. Authorized institutions (police, inspection stations, registration authorities, insurers) write events about a vehicle's life; anyone in the world can read the full history by entering a VIN. Once written, records cannot be altered or deleted — solving the core problem of odometer fraud, hidden damage, and fragmented data across countries.

## Why this exists

Today, vehicle history is split across dozens of disconnected silos: each insurer, each country's registry, each workshop chain holds its own data. A buyer in Poland purchasing a car imported from Germany has no way to verify its full history. Centralized solutions (carVertical, AutoDNA) depend on bilateral data deals and operate per-country. A blockchain-based registry lets multiple competing institutions write to one shared, neutral source of truth — without anyone owning it.

## User roles

The system has **two distinct user groups** and therefore two main interfaces.

### Writers (authorized institutions only)

Onboarded and verified before they can write. Each writer has a Solana wallet whose public key is registered on-chain as an `Authority` with a defined type:

| Authority type | What they typically write |
|---|---|
| **Police** | accident reports, theft reports, recovery records |
| **Inspection station (SKP)** | technical inspection result + mileage |
| **Registration office** | first registration, ownership transfer, deregistration, scrapping |
| **Insurer** | accident damage reports, total loss declarations, claim history |
| **Customs / import authority** | import event, country of origin, original mileage |
| **Authorized service center (OEM)** | service records, recall completion, mileage |

Writers log in with their wallet, fill out a structured form for the event type, optionally upload photos, and sign a transaction. The cost per event is a fraction of a cent.

### Readers (everyone — public, free)

Anyone can enter a VIN on a public page and instantly see the full event timeline of that vehicle: every inspection, every accident, every owner change, every recorded mileage reading. Including:

- Government agencies cross-checking imported vehicles
- UFG and other insurance bureaus checking fraud risk
- Police verifying a vehicle's status during a stop
- Private buyers doing due diligence before purchase
- Workshops checking history before a major repair

The basic timeline is free and public. Detailed reports (PDF export, photos, full document hashes verified) can be paywalled at a low price (~1 EUR via Solana Pay) to fund operations.

## Core features

### 1. Authority onboarding portal

- Admin-only flow (initially controlled by us, later by a multi-sig council)
- Adds a new authority's wallet public key to the on-chain registry
- Assigns its type and country
- Can revoke authority access if compromised

### 2. Writer portal — `app.vehiclehistory.xyz/write`

- Wallet login (Phantom, Solflare)
- "Register new vehicle" form: VIN, make, model, year (only once per VIN, by the first authority)
- "Add event" form with event-type-specific fields:
  - **Inspection**: result (pass/fail), mileage, defects, photos
  - **Accident**: severity, damaged areas, mileage, photos of damage, claim ID
  - **Mileage reading**: just the number + date
  - **Ownership transfer**: previous owner hash, new owner hash, sale price (optional)
  - **Theft / recovery**: status, date
  - **Import**: country of origin, original mileage
- Photos uploaded to Arweave (permanent, decentralized storage); only the file hash and Arweave transaction ID go on-chain
- Anti-rollback rule enforced on-chain: a new mileage record cannot be lower than the previous one — protocol-level fraud prevention

### 3. Public lookup page — `vehiclehistory.xyz`

- Search bar: enter VIN → instant lookup
- Vehicle summary: make/model/year, current registered owner status, total events
- Event timeline (newest first): event type, date, mileage, authority who wrote it (with type icon), thumbnail of attached photos
- Click any event → expanded view: all fields, full-size photos, "verify integrity" button (recomputes hash and confirms data hasn't been tampered with)
- Optional paid PDF export
- Read-only, no wallet required, mobile-friendly

### 4. Authority directory page

- Lists all currently active authorities
- Their type, country, number of events written, status (active / revoked)
- Builds public trust by making the writer set transparent

## Architecture (one-paragraph version)

The system runs as a **Solana smart contract (program) written in Anchor**. The program manages three on-chain account types: `Vehicle` (one per VIN), `Authority` (one per institution), and `VehicleEvent` (one per event, stored in a compressed Merkle tree for cost efficiency). Photos and large documents are uploaded to **Arweave** for permanent decentralized storage; only their content hashes are stored on-chain. The frontend is a **Next.js web app** that talks to Solana via the standard wallet adapter for writers, and via the **Helius RPC indexer** for fast public reads. There is no traditional backend database — the blockchain *is* the database.

## Authorization model

- Only wallets registered as `Authority` can call `write_event`. Any other caller is rejected at the program level (not the UI level — this is enforced cryptographically).
- The admin multi-sig can add or revoke authorities at any time.
- Each event permanently records which authority wrote it. If an authority is later revoked for misconduct, their past events are flagged but not deleted (immutability is a feature here — the audit trail must remain intact).
- A future trust-score system can weight events by authority reputation, but v1 treats all authorities as equal.

## Privacy considerations

- VINs are public information (visible on the windshield), so storing them on-chain is legally fine.
- Personal owner data is **never written on-chain** — at most a hash of the owner's ID document for transfer events. The actual identity stays in the writer's own systems.
- Photos may contain sensitive details (license plates, faces) — writers are responsible for redacting before upload, and the UI will assist with this.
- GDPR right-to-erasure: handled by deleting the off-chain Arweave content (when legally required) — the on-chain hash becomes meaningless without the source data.

## MVP scope (first release)

Targeting a working product in **6-8 weeks**:

1. Anchor program deployed on Solana devnet with `register_vehicle`, `write_event`, `register_authority`, `revoke_authority`
2. Writer portal supporting **two event types**: technical inspection and mileage reading
3. Public lookup page with VIN search and event timeline
4. Photo upload to Arweave with on-chain hash anchoring
5. One pilot partner onboarded as the first authority (e.g. a single inspection station chain or insurer)
6. ~100 real vehicles in the registry as proof of concept

## Out of scope for MVP (v2 and later)

- Tokenized incentive layer (rewarding workshops with tokens for writing events)
- Mobile app
- Cross-chain bridges
- Ownership NFT / digital title
- Trust-score system
- AI-based fraud pattern detection across events

## Tech stack summary

| Layer | Technology |
|---|---|
| Blockchain | Solana (devnet → mainnet) |
| Smart contract framework | Anchor (Rust) |
| Compressed event storage | Metaplex Bubblegum |
| Off-chain file storage | Arweave (via Irys SDK) |
| Indexer | Helius DAS API |
| Frontend | Next.js 14 + TypeScript |
| Wallet integration | Solana Wallet Adapter |
| Payments | Solana Pay (USDC) |

---

*Next concrete step: lock the data model — exactly which fields each event type carries — before writing any code.*


---

Blockchain Vehicle Passport System

I want to create a blockchain-based digital passport system for vehicles. The main idea is that every car should have its own unique digital history from the moment it is manufactured. This history cannot be secretly deleted, changed, or rewritten later.

When a manufacturer such as Volvo, BMW, Toyota, or another car company produces a new vehicle, an NFT passport is created for that specific car. This NFT is not just an image. It works as a digital passport for the vehicle. It contains the main information about the car, such as VIN, brand, model, year of production, color, equipment package, engine type, version, country of production, and other important factory details.

In other words, every physical car gets its own digital twin on the blockchain.

Example:

Volvo XC60
Year: 2026
Color: Black
Configuration: Full
VIN: XXXXXXX
Engine: Hybrid
Vehicle Passport: NFT

When a person buys the car from a dealer or receives it after production, they also receive access to its digital passport. This passport follows the car throughout its entire life.

The main goal of the system is to make vehicle history much more transparent for future buyers.

Today, when someone buys a used car, they often do not know the full truth about it. The seller can hide an accident, roll back the mileage, avoid mentioning serious repairs, replace parts, or show an incomplete service history. The buyer is forced to trust the seller, a paper service book, or third-party databases that may be incomplete.

My idea solves this problem with blockchain.

If something important happens to the car, trusted organizations can add information to its digital passport. For example, if the car is involved in an accident, the police can record the accident and send this information to the blockchain. The record can include what happened, when it happened, where it happened, how serious the damage was, which parts of the car were affected, and also attach accident photos, reports, and documents.

Insurance companies can also add information. For example, if an insurance claim was opened after the accident, the insurance company can add details about the claim, the damage amount, the type of damage, the payout decision, the repair process, and other important information. Service centers can add information about repairs, replaced parts, maintenance, and the mileage at the time of service.

As a result, the important history of the vehicle is collected in one place.

Different trusted participants can add data to the system:

- vehicle manufacturers;
- police;
- insurance companies;
- official service centers;
- inspection stations;
- dealers;
- leasing companies;
- the vehicle’s own telematics system.

For example, if the car was involved in an accident, its history could show:

Accident Report
Date: 12.04.2027
Source: Police
Damage: Front bumper, left headlight
Severity: Medium
Photos: attached
Insurance claim: Yes

If the car was repaired, the next record could show:

Repair Report
Date: 20.04.2027
Source: Official Service Center
Parts replaced: front bumper, left headlight
Mileage: 42,000 km
Documents: attached

If there was an insurance payout, the system could show:

Insurance Claim
Date: 15.04.2027
Source: Insurance Company
Claim type: Accident damage
Damage value: 4,500 EUR
Status: Completed

All of this information is linked to one digital passport of the vehicle.

The most important part is that once a record is added to the blockchain, it cannot be secretly removed or replaced. If the car was involved in an accident, that information stays in the history. If the mileage was recorded at a specific point, it will not be possible later to quietly show a lower mileage and hide the previous record.

For example, if the history already contains:

2027 — 80,000 km

and later the seller tries to sell the car as if it has:

45,000 km

the buyer will immediately see a warning about possible mileage rollback.

The idea can also include automatic data from the car itself. For example, the vehicle can send a mileage confirmation to its digital passport every 10,000 kilometers. This means the mileage history is built gradually and automatically:

10,000 km — verified
20,000 km — verified
30,000 km — verified
40,000 km — verified
50,000 km — verified

This makes mileage fraud much harder, because the buyer can see previous verified mileage checkpoints.

For the buyer, the system should work very simply.

A person wants to buy a used car. They open a website or app, enter the VIN, or scan a QR code connected to the vehicle’s NFT passport. After that, they see a full report:

- basic vehicle information;
- equipment package;
- ownership history;
- mileage history;
- accidents;
- insurance claims;
- repairs;
- replaced parts;
- maintenance history;
- photos of damage;
- documents;
- mileage rollback risk;
- overall vehicle status.

This means the buyer no longer has to fully trust the seller’s words. They can open the vehicle history and check what really happened to the car.

The main value of the project is trust.

The used car market is often not transparent. People are afraid of buying cars that were damaged in accidents, cars with rolled-back mileage, or cars with hidden problems. This system creates a transparent vehicle history where important events are confirmed by official sources and stored on the blockchain.
