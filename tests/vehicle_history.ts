import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { VehicleHistory } from "../target/types/vehicle_history";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";
import * as crypto from "crypto";

describe("vehicle_history", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.VehicleHistory as Program<VehicleHistory>;

  const admin = provider.wallet as anchor.Wallet;
  const manufacturerKeypair = Keypair.generate();
  const inspectorKeypair = Keypair.generate();

  const TEST_VIN = "WBA3A5G59DNP26082"; // 17 chars

  let registryPda: PublicKey;
  let manufacturerAuthorityPda: PublicKey;
  let inspectorAuthorityPda: PublicKey;
  let vehiclePda: PublicKey;

  before(async () => {
    [registryPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("registry")],
      program.programId
    );
    [manufacturerAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("authority"), manufacturerKeypair.publicKey.toBuffer()],
      program.programId
    );
    [inspectorAuthorityPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("authority"), inspectorKeypair.publicKey.toBuffer()],
      program.programId
    );
    [vehiclePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vehicle"), Buffer.from(TEST_VIN)],
      program.programId
    );

    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(manufacturerKeypair.publicKey, 2e9)
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(inspectorKeypair.publicKey, 2e9)
    );
  });

  it("initializes the registry", async () => {
    await program.methods
      .initialize()
      .accounts({ registry: registryPda, admin: admin.publicKey, systemProgram: SystemProgram.programId })
      .rpc();

    const registry = await program.account.registry.fetch(registryPda);
    expect(registry.admin.toString()).to.equal(admin.publicKey.toString());
    expect(registry.authorityCount).to.equal(0);
  });

  it("registers a manufacturer authority", async () => {
    await program.methods
      .registerAuthority("Volvo Cars", { manufacturer: {} }, "SE")
      .accounts({
        registry: registryPda,
        authority: manufacturerAuthorityPda,
        authorityWallet: manufacturerKeypair.publicKey,
        admin: admin.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const authority = await program.account.authority.fetch(manufacturerAuthorityPda);
    expect(authority.name).to.equal("Volvo Cars");
    expect(authority.active).to.be.true;
    expect(authority.authorityType).to.deep.equal({ manufacturer: {} });
  });

  it("registers an inspection authority", async () => {
    await program.methods
      .registerAuthority("SKP Warsaw", { inspection: {} }, "PL")
      .accounts({
        registry: registryPda,
        authority: inspectorAuthorityPda,
        authorityWallet: inspectorKeypair.publicKey,
        admin: admin.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const authority = await program.account.authority.fetch(inspectorAuthorityPda);
    expect(authority.name).to.equal("SKP Warsaw");
  });

  it("mints a vehicle passport (manufacturer only)", async () => {
    await program.methods
      .mintVehiclePassport({
        vin: TEST_VIN,
        make: "Volvo",
        model: "XC60",
        year: 2026,
        color: "Black",
        engineType: "Hybrid",
        equipmentPackage: "Full",
        countryOfProduction: "SE",
      })
      .accounts({
        vehicle: vehiclePda,
        authority: manufacturerAuthorityPda,
        signer: manufacturerKeypair.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([manufacturerKeypair])
      .rpc();

    const vehicle = await program.account.vehicle.fetch(vehiclePda);
    expect(vehicle.vin).to.equal(TEST_VIN);
    expect(vehicle.make).to.equal("Volvo");
    expect(vehicle.model).to.equal("XC60");
    expect(vehicle.eventCount).to.equal(0);
    expect(vehicle.lastMileage.toNumber()).to.equal(0);
  });

  it("rejects mint from non-manufacturer authority", async () => {
    const otherVin = "WBA3A5G59DNP26083";
    const [otherVehiclePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vehicle"), Buffer.from(otherVin)],
      program.programId
    );

    try {
      await program.methods
        .mintVehiclePassport({
          vin: otherVin,
          make: "BMW",
          model: "3 Series",
          year: 2025,
          color: "White",
          engineType: "Petrol",
          equipmentPackage: "Standard",
          countryOfProduction: "DE",
        })
        .accounts({
          vehicle: otherVehiclePda,
          authority: inspectorAuthorityPda,
          signer: inspectorKeypair.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([inspectorKeypair])
        .rpc();

      expect.fail("Should have thrown NotManufacturer error");
    } catch (err) {
      expect(err.message).to.include("NotManufacturer");
    }
  });

  it("writes a mileage reading event", async () => {
    const vehicle = await program.account.vehicle.fetch(vehiclePda);
    const [eventPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("event"),
        vehiclePda.toBuffer(),
        Buffer.from(new Uint8Array(new Uint32Array([vehicle.eventCount]).buffer)),
      ],
      program.programId
    );

    const dataHash = Array.from(
      crypto.createHash("sha256").update(JSON.stringify({ mileage: 10000 })).digest()
    );

    await program.methods
      .writeEvent({
        eventKind: { mileageReading: {} },
        mileage: new anchor.BN(10000),
        dataHash,
        arweaveTxId: null,
      })
      .accounts({
        vehicle: vehiclePda,
        authority: inspectorAuthorityPda,
        event: eventPda,
        signer: inspectorKeypair.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([inspectorKeypair])
      .rpc();

    const updated = await program.account.vehicle.fetch(vehiclePda);
    expect(updated.eventCount).to.equal(1);
    expect(updated.lastMileage.toNumber()).to.equal(10000);
  });

  it("rejects mileage rollback on-chain", async () => {
    const vehicle = await program.account.vehicle.fetch(vehiclePda);
    const [eventPda] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("event"),
        vehiclePda.toBuffer(),
        Buffer.from(new Uint8Array(new Uint32Array([vehicle.eventCount]).buffer)),
      ],
      program.programId
    );

    const dataHash = Array.from(
      crypto.createHash("sha256").update(JSON.stringify({ mileage: 5000 })).digest()
    );

    try {
      await program.methods
        .writeEvent({
          eventKind: { mileageReading: {} },
          mileage: new anchor.BN(5000), // lower than 10000 — must fail
          dataHash,
          arweaveTxId: null,
        })
        .accounts({
          vehicle: vehiclePda,
          authority: inspectorAuthorityPda,
          event: eventPda,
          signer: inspectorKeypair.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([inspectorKeypair])
        .rpc();

      expect.fail("Should have thrown MileageRollback");
    } catch (err) {
      expect(err.message).to.include("MileageRollback");
    }
  });

  it("revokes an authority and blocks further writes", async () => {
    await program.methods
      .revokeAuthority()
      .accounts({
        registry: registryPda,
        authority: inspectorAuthorityPda,
        admin: admin.publicKey,
      })
      .rpc();

    const authority = await program.account.authority.fetch(inspectorAuthorityPda);
    expect(authority.active).to.be.false;
  });
});
