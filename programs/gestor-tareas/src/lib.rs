use anchor_lang::prelude::*;

// ID del programa (recuerda cambiarlo al hacer deploy)
declare_id!("");

#[program]
pub mod gestor_tareas {
    use super::*;

    //////////////////////////// Instruccion: Crear Sistema de Tareas /////////////////////////////////////
    /*
    Inicializa la PDA principal donde se almacenarán todas las tareas.
    
    Parametros:
        * nombre_sistema -> nombre del sistema -> string
     */
    pub fn inicializar_sistema(
        context: Context<NuevoSistema>,
        nombre_sistema: String,
    ) -> Result<()> {
        let owner_id = context.accounts.owner.key();
        msg!("Administrador del sistema: {}", owner_id);

        let tareas: Vec<Tarea> = Vec::new();

        context.accounts.sistema.set_inner(SistemaTareas {
            owner: owner_id,
            nombre_sistema,
            tareas,
        });

        Ok(())
    }

    //////////////////////////// Instruccion: Registrar Tarea /////////////////////////////////////
    /*
    Agrega una nueva tarea al sistema.
    
    Parametros:
        * nombre -> nombre de la tarea
        * asignatura -> materia de la tarea
        * fecha_entrega -> fecha límite
     */
    pub fn registrar_tarea(
        context: Context<GestionTarea>,
        nombre: String,
        asignatura: String,
        fecha_entrega: String,
    ) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tarea = Tarea {
            nombre,
            asignatura,
            fecha_entrega,
        };

        context.accounts.sistema.tareas.push(tarea);
        msg!("Tarea registrada correctamente.");

        Ok(())
    }

    //////////////////////////// Instruccion: Modificar Fecha /////////////////////////////////////
    /*
    Modifica la fecha de entrega de una tarea buscándola por su nombre.
    
    Parametros:
        * nombre -> nombre de la tarea
        * nueva_fecha -> nueva fecha de entrega
     */
    pub fn modificar_fecha(
        context: Context<GestionTarea>,
        nombre: String,
        nueva_fecha: String,
    ) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tareas = &mut context.accounts.sistema.tareas;

        for i in 0..tareas.len() {
            if tareas[i].nombre == nombre {
                tareas[i].fecha_entrega = nueva_fecha.clone();
                msg!("Fecha actualizada para {}: {}", nombre, nueva_fecha);
                return Ok(());
            }
        }

        Err(Errores::TareaNoExiste.into())
    }

    //////////////////////////// Instruccion: Ver Tareas /////////////////////////////////////
    /*
    Muestra todas las tareas registradas.
     */
    pub fn ver_tareas(context: Context<GestionTarea>) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        msg!("Lista de tareas: {:#?}", context.accounts.sistema.tareas);
        Ok(())
    }

    //////////////////////////// Instruccion: Eliminar Tarea /////////////////////////////////////
    /*
    Elimina una tarea por su nombre.
    
    Parametros:
        * nombre -> nombre de la tarea
     */
    pub fn eliminar_tarea(context: Context<GestionTarea>, nombre: String) -> Result<()> {
        require!(
            context.accounts.sistema.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tareas = &mut context.accounts.sistema.tareas;

        for i in 0..tareas.len() {
            if tareas[i].nombre == nombre {
                tareas.remove(i);
                msg!("Tarea {} eliminada.", nombre);
                return Ok(());
            }
        }

        Err(Errores::TareaNoExiste.into())
    }
}

// Errores personalizados
#[error_code]
pub enum Errores {
    #[msg("Acceso denegado. No eres el administrador.")]
    NoEresElOwner,
    #[msg("La tarea no existe.")]
    TareaNoExiste,
}

#[account]
#[derive(InitSpace)]
pub struct SistemaTareas {
    pub owner: Pubkey,

    #[max_len(80)]
    pub nombre_sistema: String,

    #[max_len(50)] // máximo 50 tareas
    pub tareas: Vec<Tarea>,
}

// Struct de Tarea
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Tarea {
    #[max_len(60)]
    pub nombre: String,

    #[max_len(50)]
    pub asignatura: String,

    #[max_len(30)]
    pub fecha_entrega: String,
}

// Contexto para inicializar
#[derive(Accounts)]
pub struct NuevoSistema<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = SistemaTareas::INIT_SPACE + 8,
        seeds = [b"tarea", owner.key().as_ref()], // 👈 semilla cambiada
        bump
    )]
    pub sistema: Account<'info, SistemaTareas>,

    pub system_program: Program<'info, System>,
}

// Contexto para CRUD
#[derive(Accounts)]
pub struct GestionTarea<'info> {
    pub owner: Signer<'info>,

    #[account(mut)]
    pub sistema: Account<'info, SistemaTareas>,
}
