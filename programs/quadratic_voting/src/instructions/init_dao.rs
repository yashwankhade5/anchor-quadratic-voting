use anchor_lang::prelude::*;

use crate::{states::{Dao,Args}};

#[derive(Accounts)]
#[instruction(dao_name:String)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer = signer,
        space = 8 + Dao::INIT_SPACE,
        seeds = [b"dao",signer.key().as_ref(), dao_name.as_bytes()],
        bump
    )]
    pub dao: Account<'info, Dao>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn init_dao(&mut self, args: Args, bumps:InitializeBumps) -> Result<()> {
        self.dao.set_inner(Dao {
            dao_name: args.dao_name,
            token_mint: args.vote_token_mint,
            authority: self.signer.key(),
            proposal_count: 0,
            bump: bumps.dao,
        });
        Ok(())
    }
}