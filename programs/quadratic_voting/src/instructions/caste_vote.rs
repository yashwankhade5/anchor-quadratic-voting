use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};

use crate::states::*;

#[derive(Accounts)]
#[instruction(args: CastVoteArgs)]
pub struct CastVote<'info> {
    #[account(mut)]
    pub voter: Signer<'info>,
    #[account(
        seeds = [b"dao",args.dao_creator.as_ref(), args.dao_name.as_bytes()],
        bump = dao.bump
    )]
    pub dao: Account<'info, Dao>,
    #[account(
        mut,
        seeds = [b"proposal",dao.key().as_ref(), &args.proposal_index.to_le_bytes()],
        bump = proposal.bumps
    )]
    pub proposal: Account<'info, Proposal>,
    #[account(
        init,
        payer = voter,
        space = Vote::DISCRIMINATOR.len() + Vote::INIT_SPACE,
        seeds = [b"vote", voter.key().as_ref(), proposal.key().as_ref()],
        bump
    )]
    pub vote: Account<'info, Vote>,
    #[account(address = dao.token_mint)]
    pub vote_token_mint: Account<'info, Mint>,
    #[account(
        associated_token::authority = voter,
        associated_token::mint = vote_token_mint
    )]
    pub voter_ata: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct CastVoteArgs {
    pub dao_name: String,
    pub dao_creator: Pubkey,
    pub proposal_index: u64,
    pub vote: VoteChoice,
}

impl<'info> CastVote<'info> {
    pub fn cast_vote(&mut self, args: CastVoteArgs, bumps:CastVoteBumps) -> Result<()> {
        let vote_credit = (self.voter_ata.amount as f64).sqrt() as u64;
        match args.vote {
            VoteChoice::Yes => self.proposal.vote_yes += vote_credit,
            VoteChoice::No => self.proposal.vote_no += vote_credit,
        };

        self.vote.set_inner(Vote {
            authority: self.voter.key(),
            vote_type: args.vote,
            vote_credit,
            bump: bumps.vote,
        });
        Ok(())
    }
} 