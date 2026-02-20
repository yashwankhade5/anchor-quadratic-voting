
use anchor_lang::prelude::*;


#[account]
#[derive(InitSpace)]
pub struct Dao{
    pub authority:Pubkey,
    #[max_len(20)]
    pub dao_name:String,
    pub proposal_count:u8,
    pub token_mint:Pubkey,
    pub bump:u8
}
#[account]
#[derive(InitSpace)]
pub struct Proposal{
    pub authority:Pubkey,
    #[max_len(20)]
    pub proposal_name:String,
    #[max_len(200)]
    pub proposal_discrption:String,
    pub vote_yes:u64,
    pub vote_no:u64,
    pub bumps:u8
}
#[account]
#[derive(InitSpace)]
pub struct Vote{
    pub authority:Pubkey,
    pub vote_type:VoteChoice,
    pub vote_credit: u64,
    pub bump:u8
}

#[derive(AnchorSerialize,AnchorDeserialize,InitSpace,Clone)]
pub enum VoteChoice{
    Yes,
    No
}
#[derive(AnchorDeserialize, AnchorSerialize)]
pub struct Args {
    pub dao_name: String,
    pub vote_token_mint: Pubkey,
}
