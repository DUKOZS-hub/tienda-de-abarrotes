use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("11111111111111111111111111111111");

#[program]
pub mod tiendachingona {
    use super::*;

    pub fn crear_tienda(ctx: Context<CrearTienda>, nombre: String) -> Result<()> {
        require!(nombre.len() <= 32, ErrorTienda::NombreLargo);
        let tienda = &mut ctx.accounts.tienda;
        tienda.dueno = ctx.accounts.dueno.key();
        tienda.nombre = nombre;
        tienda.total_productos = 0;
        Ok(())
    }

    pub fn agregar_producto(
        ctx: Context<AgregarProducto>,
        nombre: String,
        precio: u64,
        stock: u64,
    ) -> Result<()> {
        require!(nombre.len() <= 32, ErrorTienda::NombreLargo);
        let tienda = &mut ctx.accounts.tienda;
        let producto = &mut ctx.accounts.producto;
        producto.tienda = tienda.key();
        producto.id = tienda.total_productos;
        producto.nombre = nombre;
        producto.precio = precio;
        producto.stock = stock;
        tienda.total_productos = tienda
            .total_productos
            .checked_add(1)
            .ok_or(ErrorTienda::Overflow)?;
        Ok(())
    }

    pub fn comprar(ctx: Context<Comprar>, cantidad: u64) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        require!(cantidad > 0, ErrorTienda::CantidadInvalida);
        require!(producto.stock >= cantidad, ErrorTienda::SinStock);

        let total = producto
            .precio
            .checked_mul(cantidad)
            .ok_or(ErrorTienda::Overflow)?;

        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.comprador.to_account_info(),
                    to: ctx.accounts.dueno.to_account_info(),
                },
            ),
            total,
        )?;

        producto.stock -= cantidad;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CrearTienda<'info> {
    #[account(
        init,
        payer = dueno,
        space = 8 + 32 + (4 + 32) + 8,
        seeds = [b"tienda", dueno.key().as_ref()],
        bump
    )]
    pub tienda: Account<'info, Tienda>,
    #[account(mut)]
    pub dueno: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AgregarProducto<'info> {
    #[account(mut, has_one = dueno)]
    pub tienda: Account<'info, Tienda>,
    #[account(
        init,
        payer = dueno,
        space = 8 + 32 + 8 + (4 + 32) + 8 + 8,
        seeds = [b"producto", tienda.key().as_ref(), &tienda.total_productos.to_le_bytes()],
        bump
    )]
    pub producto: Account<'info, Producto>,
    #[account(mut)]
    pub dueno: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Comprar<'info> {
    #[account(has_one = dueno)]
    pub tienda: Account<'info, Tienda>,
    #[account(mut, has_one = tienda)]
    pub producto: Account<'info, Producto>,
    #[account(mut)]
    pub comprador: Signer<'info>,
    /// CHECK: se valida con has_one en tienda; solo recibe SOL
    #[account(mut)]
    pub dueno: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Tienda {
    pub dueno: Pubkey,
    pub nombre: String,
    pub total_productos: u64,
}

#[account]
pub struct Producto {
    pub tienda: Pubkey,
    pub id: u64,
    pub nombre: String,
    pub precio: u64, // en lamports
    pub stock: u64,
}

#[error_code]
pub enum ErrorTienda {
    #[msg("El nombre es muy largo (max 32)")]
    NombreLargo,
    #[msg("No hay stock suficiente")]
    SinStock,
    #[msg("Cantidad invalida")]
    CantidadInvalida,
    #[msg("Overflow en la operacion")]
    Overflow,
}
