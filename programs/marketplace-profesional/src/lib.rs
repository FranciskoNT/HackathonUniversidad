use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction;
use anchor_lang::solana_program::program::invoke;

declare_id!("93gv5p5pmLG5WoxVPVWDjFy67j6gQBp6Mnkd1CHJD4kJ");

#[program]
pub mod marketplace_profesional {
    use super::*;

/// 1. Inicializar el Marketplace (Prigrama)
    pub fn inicializar_sistema(ctx: Context<InicializarSistema>, comision_porcentaje: u64) -> Result<()> {
        let config = &mut ctx.accounts.config_sistema;
        config.admin = *ctx.accounts.admin.key;
        config.comision_porcentaje = comision_porcentaje;
        Ok(())
    }

/// 2.Sección del Vendedor: Agregar Producto
    pub fn agregar_producto(
        ctx: Context<AgregarProducto>,
        id: u32,
        nombre: String,
        precio: u64,
        categoria: String,
        stock: u32,
    ) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        producto.id = id;
        producto.vendedor = *ctx.accounts.vendedor.key;
        producto.nombre = nombre;
        producto.precio = precio;
        producto.categoria = categoria;
        producto.stock = stock;
        Ok(())
    }

/// 3. Sección del vendedor: Editar Producto
    pub fn editar_producto(
        ctx: Context<EditarProducto>,
        _id: u32,
        nombre: String,
        precio: u64,
        categoria: String,
        stock: u32,
    ) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        producto.nombre = nombre;
        producto.precio = precio;
        producto.categoria = categoria;
        producto.stock = stock;
        Ok(())
    }

/// 4. Sección del comprador: Realización de pago y repatición de fondos
    pub fn realizar_compra(ctx: Context<RealizarCompra>, cantidad: u32) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        let config = &ctx.accounts.config_sistema;
        
    // Validación de Stock
        require!(producto.stock >= cantidad, ErrorCode::SinStock);

        let total_bruto = producto.precio * cantidad as u64;
        let monto_comision = (total_bruto * config.comision_porcentaje) / 100;
        let monto_vendedor = total_bruto - monto_comision;

    //Pago al Vendedor
        let tx_vendedor = system_instruction::transfer(
            &ctx.accounts.comprador.key(),
            &ctx.accounts.vendedor.key(),
            monto_vendedor,
        );
        invoke(&tx_vendedor, &[
            ctx.accounts.comprador.to_account_info(),
            ctx.accounts.vendedor.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ])?;

    //Pago de comisión al tesorero
        let tx_admin = system_instruction::transfer(
            &ctx.accounts.comprador.key(),
            &ctx.accounts.admin.key(),
            monto_comision,
        );
        invoke(&tx_admin, &[
            ctx.accounts.comprador.to_account_info(),
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ])?;

    //Actualización del Stock
        producto.stock -= cantidad;

        msg!("Venta completada. Vendedor recibió: {}, Admin recibió: {}", monto_vendedor, monto_comision);
        Ok(())
    }

/// 5. Sección del Vendedor: Eliminación del producto
    pub fn eliminar_producto(_ctx: Context<EliminarProducto>, _id: u32) -> Result<()> {
        Ok(())
    }
}

//Sistema de cuetas

#[account]
pub struct ConfigSistema {
    pub admin: Pubkey,
    pub comision_porcentaje: u64,
}

#[account]
pub struct Producto {
    pub id: u32,
    pub vendedor: Pubkey,
    pub nombre: String,
    pub precio: u64,
    pub categoria: String,
    pub stock: u32,
}

//Validaciones de cuentas y productos

#[derive(Accounts)]
pub struct InicializarSistema<'info> {
    #[account(init, payer = admin, space = 8 + 32 + 8, seeds = [b"config"], bump)]
    pub config_sistema: Account<'info, ConfigSistema>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u32)]
pub struct AgregarProducto<'info> {
    #[account(
        init, 
        payer = vendedor, 
        space = 8 + 4 + 32 + 40 + 8 + 40 + 4, 
        seeds = [b"producto", vendedor.key().as_ref(), &id.to_le_bytes()], 
        bump
    )]
    pub producto: Account<'info, Producto>,
    #[account(mut)]
    pub vendedor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u32)]
pub struct EditarProducto<'info> {
    #[account(mut, seeds = [b"producto", vendedor.key().as_ref(), &id.to_le_bytes()], bump, has_one = vendedor)]
    pub producto: Account<'info, Producto>,
    pub vendedor: Signer<'info>,
}

#[derive(Accounts)]
pub struct RealizarCompra<'info> {
    #[account(mut, has_one = vendedor)]
    pub producto: Account<'info, Producto>,
    #[account(seeds = [b"config"], bump)]
    pub config_sistema: Account<'info, ConfigSistema>,
    #[account(mut)]
    pub comprador: Signer<'info>,
    /// CHECK: Recibe el pago neto
    #[account(mut)]
    pub vendedor: AccountInfo<'info>,
    /// CHECK: Recibe la comisión (debe coincidir con el admin en config)
    #[account(mut, constraint = admin.key() == config_sistema.admin)]
    pub admin: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u32)]
pub struct EliminarProducto<'info> {
    #[account(mut, close = vendedor, seeds = [b"producto", vendedor.key().as_ref(), &id.to_le_bytes()], bump, has_one = vendedor)]
    pub producto: Account<'info, Producto>,
    #[account(mut)]
    pub vendedor: Signer<'info>,
}

//Notificación de stock insuficiente0
#[error_code]
pub enum ErrorCode {
    #[msg("No hay suficiente stock disponible.")]
    SinStock,
}