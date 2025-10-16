use anchor_lang::prelude::*;

declare_id!("8CdKQmkYQUMnuRLYTXncSJW8CYzjZvaqmAizexVWGDDn");

#[program]
pub mod ammanchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
