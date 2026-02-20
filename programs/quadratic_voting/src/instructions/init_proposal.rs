use anchor_lang::prelude::*;
use crate::states::*;

#[derive(Accounts)]
#[instruction(args: ProposalArgs)]
pub struct InitializeProposal<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"dao",args.dao_creator.as_ref(), args.dao_name.as_bytes()],
        bump = dao.bump
    )]
    pub dao: Account<'info, Dao>,
    #[account(
        init,
        payer = signer,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", dao.key().as_ref(), &dao.proposal_count.to_le_bytes()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    pub system_program: Program<'info, System>,
}

#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct ProposalArgs {
    pub dao_name: String,
    pub dao_creator: Pubkey,
    pub proposal_name: String,
    pub proposal_description: String,
}

impl<'info> InitializeProposal<'info> {
    pub fn init_proposal(
        &mut self,
        args: ProposalArgs,
        bumps: InitializeProposalBumps,
    ) -> Result<()> {
        self.dao.proposal_count += 1;

        self.proposal.set_inner(Proposal {
            authority: self.signer.key(),
            proposal_name: args.proposal_name,
         proposal_discrption: args.proposal_description,
            vote_yes: 0,
            vote_no: 0,
            bumps: bumps.proposal,
        });
        Ok(())
    }
}