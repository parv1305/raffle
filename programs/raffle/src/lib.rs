use anchor_lang::prelude::*;

declare_id!("DW8Kio8WFnQ3yePXuzPXPKiNcVrk3BkDm9xfy8rBWNJZ");

#[program]
pub mod raffle {
    use super::*;

    pub fn initialize_raffle(
        ctx: Context<InitializeRaffle>,
        ticket_price: u64,
        max_tickets: u32,
        fee_percent: u8,
    ) -> Result<()> {

        let raffle = &mut ctx.accounts.raffle;

        raffle.payer = ctx.accounts.payer.key();
        raffle.ticket_price = ticket_price;
        raffle.max_tickets = max_tickets;
        raffle.total_tickets = 0;
        raffle.participants = Vec::new();
        raffle.winner = Pubkey::default();
        raffle.is_drawn = false;
        raffle.total_pool = 0;
        raffle.owner_fee_collected = 0;
        raffle.fee_percent = fee_percent;
        raffle.prize_claimed = false;

        msg!("Raffle initialized");

        Ok(())
    }

    pub fn buy_ticket(ctx: Context<BuyTicket>) -> Result<()> {

        let raffle_key = ctx.accounts.raffle.key();
        let price = ctx.accounts.raffle.ticket_price;

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.buyer.key(),
            &raffle_key,
            price,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.buyer.to_account_info(),
                ctx.accounts.raffle.to_account_info(),
            ],
        )?;

        let raffle = &mut ctx.accounts.raffle;

        require!(
            raffle.total_tickets < raffle.max_tickets,
            RaffleError::RaffleFull
        );

        raffle.total_tickets += 1;
        raffle.total_pool += price;

        raffle.participants.push(ctx.accounts.buyer.key());

        msg!("Ticket purchased");

        Ok(())
    }

    pub fn draw_winner(ctx: Context<DrawWinner>) -> Result<()> {

        let raffle = &mut ctx.accounts.raffle;

        require!(!raffle.is_drawn, RaffleError::WinnerAlreadyDrawn);
        require!(raffle.total_tickets > 0, RaffleError::NoParticipants);

        let clock = Clock::get()?;

        let random = (clock.unix_timestamp as usize) % raffle.participants.len();

        let winner = raffle.participants[random];

        raffle.winner = winner;
        raffle.is_drawn = true;

        msg!("Winner selected: {:?}", winner);

        Ok(())
    }

    pub fn claim_prize(ctx: Context<ClaimPrize>) -> Result<()> {

    // read values first (immutable access)
    let raffle_key = ctx.accounts.raffle.key();
    let pool = ctx.accounts.raffle.total_pool;
    let fee_percent = ctx.accounts.raffle.fee_percent;
    let winner_key = ctx.accounts.winner.key();

    require!(ctx.accounts.raffle.is_drawn, RaffleError::WinnerNotDrawn);
    require!(winner_key == ctx.accounts.raffle.winner, RaffleError::NotWinner);
    require!(!ctx.accounts.raffle.prize_claimed, RaffleError::AlreadyClaimed);

    let fee = pool * fee_percent as u64 / 100;
    let winner_amount = pool - fee;

    // move lamports
    **ctx.accounts.raffle.to_account_info().try_borrow_mut_lamports()? -= pool;
    **ctx.accounts.winner.to_account_info().try_borrow_mut_lamports()? += winner_amount;
    **ctx.accounts.creator.to_account_info().try_borrow_mut_lamports()? += fee;

    // now take mutable reference AFTER transfers
    let raffle = &mut ctx.accounts.raffle;

    raffle.owner_fee_collected += fee;
    raffle.prize_claimed = true;

    let claim = &mut ctx.accounts.claim_record;
    claim.raffle = raffle_key;
    claim.winner = winner_key;
    claim.amount_claimed = winner_amount;
    claim.claimed_at = Clock::get()?.unix_timestamp;

    msg!("Prize claimed successfully");

    Ok(())
 }
}


#[error_code]
pub enum RaffleError {

    #[msg("All tickets sold")]
    RaffleFull,

    #[msg("Winner already drawn")]
    WinnerAlreadyDrawn,

    #[msg("No participants")]
    NoParticipants,

    #[msg("Winner not drawn")]
    WinnerNotDrawn,

    #[msg("Caller is not winner")]
    NotWinner,

    #[msg("Prize already claimed")]
    AlreadyClaimed,
}

#[account]
#[derive(InitSpace)]
pub struct Raffle {
    pub payer: Pubkey,
    pub ticket_price: u64,
    pub max_tickets: u32,
    pub total_tickets: u32,

    #[max_len(100)]
    pub participants: Vec<Pubkey>,

    pub winner: Pubkey,
    pub is_drawn: bool,

    pub total_pool: u64,
    pub owner_fee_collected: u64,
    pub fee_percent: u8,
    pub prize_claimed: bool,
}

#[account]
#[derive(InitSpace)]
pub struct ClaimRecord {
    pub raffle: Pubkey,
    pub winner: Pubkey,
    pub amount_claimed: u64,
    pub claimed_at: i64,
}

#[derive(Accounts)]
pub struct InitializeRaffle<'info> {

    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + Raffle::INIT_SPACE,
        seeds = [b"raffle".as_ref(), payer.key().as_ref()],
        bump
    )]
    pub raffle: Account<'info, Raffle>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BuyTicket<'info> {

    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(mut)]
    pub raffle: Account<'info, Raffle>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DrawWinner<'info> {
    
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut)]
    pub raffle: Account<'info, Raffle>,


}

#[derive(Accounts)]
pub struct ClaimPrize<'info> {

    #[account(mut)]
    pub raffle: Account<'info, Raffle>,

    #[account(mut)]
    pub winner: Signer<'info>,

      #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        init,
        payer = winner,
        space = 8 + ClaimRecord::INIT_SPACE,
    )]
    pub claim_record: Account<'info, ClaimRecord>,

    pub system_program: Program<'info, System>,

}

