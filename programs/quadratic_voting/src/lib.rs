use anchor_lang::prelude::*;


mod states;
mod instructions;
use crate::instructions::*;
use crate::states::*;

declare_id!("BtnsX8uR1ENZwa6ttztRzWecuVD2nCneSZeYypuBvbCd");

#[program]
pub mod quadratic_voting {
    use super::*;

  pub fn init_dao(ctx: Context<Initialize>, args: Args) -> Result<()> {
        ctx.accounts.init_dao(args, ctx.bumps)
        
    }
  pub fn init_proposal(ctx: Context<InitializeProposal>, args: ProposalArgs) -> Result<()> {
        ctx.accounts.init_proposal(args, ctx.bumps)
    }
   
     pub fn cast_vote(ctx: Context<CastVote>, args: CastVoteArgs) -> Result<()> {
        ctx.accounts.cast_vote(args, ctx.bumps)
    }
}






