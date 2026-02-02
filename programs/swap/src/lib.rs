pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("EoVtSiG1wqRpDYjqGAC4vtkairvBzVL6Jx9ZgMf3EXza");

#[program]
pub mod swap {
    use super::*;

    //Used to make an offer. The offerer makes an offer of token A for token B
    pub fn make_offer(
        ctx: Context<MakeOffer>,
        id: u64,
        token_offered_amount: u64,
        tokens_wanted_amount: u64,
    ) -> Result<()> {
        instructions::make_offer::send_offered_tokens_to_vault(&ctx, token_offered_amount)?;
        instructions::make_offer::save_offer(ctx, id, tokens_wanted_amount)?;

        Ok(())
    }

    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        instructions::take_offer::send_wanted_tokens_to_maker(&ctx)?;
        instructions::take_offer::withdraw_and_close_vault(ctx)
    }
}
