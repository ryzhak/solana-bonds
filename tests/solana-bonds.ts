import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { BN } from "bn.js";
import { assert } from "chai";
import { SolanaBonds } from "../target/types/solana_bonds";



describe("solana-bonds", () => {
    // Configure the client to use the local cluster.
    anchor.setProvider(anchor.AnchorProvider.env());

    const program = anchor.workspace.solanaBonds as Program<SolanaBonds>;
    const [configPDA] = anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("config")],
        program.programId
    );

    it("initialize()", async () => {
        await program.methods.initialize().rpc();
        const configData = await program.account.config.fetch(configPDA);
        assert.equal(configData.bump, 254);
        assert.equal(configData.vaults.toString(), new BN(0).toString());
        assert.equal(configData.frozen, false);
    });
});
