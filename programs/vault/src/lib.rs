use anchor_lang::prelude::*;

declare_id!("HQDu4vkbXiRDSSZWjpcQ3rogHPeBDvbsxj9z6Tc61DZH");

#[program]
pub mod vault {
    use anchor_lang::solana_program::{program::{invoke, invoke_signed}, system_instruction::transfer};
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, lamports:u64) -> Result<()> {
        // account keys
        let authority_key = ctx.accounts.vault_authority.key(); 
        let vault_key = ctx.accounts.vault.key();
        
        //put favorite num
        ctx.accounts.vault.favorite_num = 7;

        //instruction
        let ix = &transfer(&authority_key, &vault_key, lamports);

        //invoke instruction
        invoke(ix, &[
            ctx.accounts.vault_authority.to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ])?;
         
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>, lamports:u64) -> Result<()>{
        let from_key = ctx.accounts.vault.key();
        let to_key = ctx.accounts.vault_authority.key();

        let ix = &transfer(&from_key, &to_key, lamports);

        let signers_seeds: &[&[&[u8]]] = &[&[b"vault", ctx.accounts.vault_authority.key.as_ref(), &[ctx.bumps.vault]]];

        invoke_signed(ix, &[
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.vault_authority.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ], signers_seeds)?;
        Ok(())
   }

}

#[derive(Accounts)]
pub struct Withdraw<'info>{
    #[account(mut)]
    vault_authority: Signer<'info>, 
    #[account(
        mut,
        seeds=[b"vault", vault_authority.key().as_ref()], 
        bump        
    )]
    /// CHECK: account owned by system program 
    vault: AccountInfo<'info>,
    system_program: Program<'info, System>
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    vault_authority: Signer<'info>,
    #[account(
        init, 
        payer=vault_authority, 
        space=8+VaultAccount::INIT_SPACE,        
        seeds=[b"vault", vault_authority.key().as_ref()],
        bump
    )]
    vault: Account<'info,VaultAccount>,
    system_program: Program<'info, System>
}

#[account]
#[derive(InitSpace)]
pub struct VaultAccount{
    favorite_num: i32,
}