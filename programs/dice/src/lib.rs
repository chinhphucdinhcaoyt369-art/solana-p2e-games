use anchor_lang::prelude::*;

declare_id!("JD5g31LreMXMZXV4XR8PJrf8sYECTuwCFJ189zfMSkRF");

#[program]
pub mod dice {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
