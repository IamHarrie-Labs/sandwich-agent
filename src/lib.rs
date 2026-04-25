use anchor_lang::prelude::*;
use anchor_spl::token::{self, TokenAccount, Transfer};

declare_id!("SndwchAgtxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx");

#[program]
pub mod sandwich_agent {
    use super::*;

    pub fn initialize_agent(ctx: Context<InitializeAgent>) -> Result<()> {
        let agent = &mut ctx.accounts.agent_state;
        agent.owner = ctx.accounts.owner.key();
        agent.is_active = true;
        agent.sandwiches_detected = 0;
        agent.sandwiches_avoided = 0;
        agent.total_slippage_saved = 0;
        agent.authority = ctx.accounts.authority.key();
        Ok(())
    }

    pub fn route_swap_safely(
        ctx: Context<RouteSafeSwap>,
        amount_in: u64,
        min_amount_out: u64,
        is_high_risk: bool,
    ) -> Result<()> {
        let agent = &mut ctx.accounts.agent_state;

        if !agent.is_active {
            return Err(AgentError::AgentNotActive.into());
        }

        let risk_score = calculate_risk_score(amount_in, min_amount_out);

        if is_high_risk || risk_score > 70 {
            agent.sandwiches_detected += 1;
            route_through_private_payment(&ctx, amount_in)?;
            agent.sandwiches_avoided += 1;
        } else {
            route_standard_swap(&ctx, amount_in, min_amount_out)?;
        }

        Ok(())
    }

    pub fn report_slippage_saved(
        ctx: Context<UpdateStats>,
        amount_saved: u64,
    ) -> Result<()> {
        let agent = &mut ctx.accounts.agent_state;
        agent.total_slippage_saved = agent.total_slippage_saved.checked_add(amount_saved)
            .ok_or(AgentError::Overflow)?;
        Ok(())
    }

    pub fn pause_agent(ctx: Context<PauseAgent>) -> Result<()> {
        let agent = &mut ctx.accounts.agent_state;
        require!(ctx.accounts.authority.key() == agent.authority, AgentError::Unauthorized);
        agent.is_active = false;
        Ok(())
    }

    pub fn resume_agent(ctx: Context<PauseAgent>) -> Result<()> {
        let agent = &mut ctx.accounts.agent_state;
        require!(ctx.accounts.authority.key() == agent.authority, AgentError::Unauthorized);
        agent.is_active = true;
        Ok(())
    }
}

fn calculate_risk_score(amount_in: u64, min_amount_out: u64) -> u8 {
    if min_amount_out == 0 {
        return 100;
    }
    let slippage_pct = ((amount_in as u128 - min_amount_out as u128) * 100) / amount_in as u128;

    if slippage_pct > 50 {
        100
    } else if slippage_pct > 20 {
        80
    } else if slippage_pct > 10 {
        60
    } else if slippage_pct > 5 {
        40
    } else {
        20
    }
}

fn route_through_private_payment(_ctx: &Context<RouteSafeSwap>, _amount: u64) -> Result<()> {
    // Integration with MagicBlock Private Payment API
    // In production, this would call the Private Payment endpoint
    // For MVP: Just emit event that swap should use private routing
    msg!("Routing through MagicBlock Private Payment API");
    Ok(())
}

fn route_standard_swap(
    ctx: &Context<RouteSafeSwap>,
    amount_in: u64,
    _min_amount_out: u64,
) -> Result<()> {
    // Standard swap routing through Jupiter or DEX
    let token_program = &ctx.accounts.token_program;

    token::transfer(
        CpiContext::new(
            token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.user_token_in.to_account_info(),
                to: ctx.accounts.vault_token_in.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        amount_in,
    )?;

    msg!("Standard swap routed, amount: {}", amount_in);
    Ok(())
}

// ============ ACCOUNTS ============

#[derive(Accounts)]
pub struct InitializeAgent<'info> {
    #[account(init, payer = owner, space = 8 + 200)]
    pub agent_state: Account<'info, AgentState>,
    pub owner: Signer<'info>,
    #[account(signer)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RouteSafeSwap<'info> {
    #[account(mut)]
    pub agent_state: Account<'info, AgentState>,
    #[account(mut)]
    pub user_token_in: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_token_in: Account<'info, TokenAccount>,
    pub user: Signer<'info>,
    pub token_program: Program<'info, token::Token>,
}

#[derive(Accounts)]
pub struct UpdateStats<'info> {
    #[account(mut)]
    pub agent_state: Account<'info, AgentState>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct PauseAgent<'info> {
    #[account(mut)]
    pub agent_state: Account<'info, AgentState>,
    pub authority: Signer<'info>,
}

// ============ STATE ============

#[account]
pub struct AgentState {
    pub owner: Pubkey,
    pub authority: Pubkey,
    pub is_active: bool,
    pub sandwiches_detected: u64,
    pub sandwiches_avoided: u64,
    pub total_slippage_saved: u64,
}

// ============ ERRORS ============

#[error_code]
pub enum AgentError {
    #[msg("Agent is not active")]
    AgentNotActive,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Overflow")]
    Overflow,
}
