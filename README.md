# Gestor de Tareas en Solana (Anchor)

## Descripción

Este proyecto es un programa desarrollado en **Solana** utilizando el framework **Anchor**, que implementa un sistema de gestión de tareas descentralizado.

Permite a un usuario (administrador) crear y gestionar tareas de manera segura dentro de la blockchain, asegurando que solo el propietario del sistema pueda realizar modificaciones.

---

## Funcionalidades

*  Inicializar un sistema de tareas
*  Registrar nuevas tareas
*  Modificar fecha de entrega
*  Visualizar tareas registradas
*  Eliminar tareas
*  Control de acceso (solo el owner puede modificar)

---

##  Arquitectura del Programa

El programa se basa en:

###  Cuenta principal: `SistemaTareas`

Almacena:

* `owner`: dirección del administrador
* `nombre_sistema`: nombre del sistema
* `tareas`: lista de tareas registradas

###  Estructura: `Tarea`

Cada tarea contiene:

* Nombre
* Asignatura
* Fecha de entrega

---

##  Conceptos Clave

* **PDA (Program Derived Address):**
  Se utiliza para almacenar el sistema de tareas de forma determinística:

  ```rust
  seeds = [b"tarea", owner.key().as_ref()]
  ```

* **Control de acceso:**
  Se valida que solo el owner pueda ejecutar acciones críticas:

  ```rust
  require!(sistema.owner == owner.key(), Errores::NoEresElOwner);
  ```

* **Persistencia en blockchain:**
  Las tareas se almacenan dentro de una cuenta en Solana.

---

##  Tecnologías utilizadas

*  Solana
*  Anchor Framework
*  Rust

---

##  Instalación y uso

### 1. Clonar el repositorio

```bash
git clone https://github.com/TU_USUARIO/TU_REPO.git
cd TU_REPO
```

### 2. Instalar dependencias

```bash
anchor build
```

### 3. Ejecutar pruebas

```bash
anchor test
```

### 4. Deploy (opcional)

```bash
anchor deploy
```

---

##  Instrucciones del Programa

###  `inicializar_sistema`

Crea el sistema de tareas asociado al usuario.

###  `registrar_tarea`

Agrega una nueva tarea al sistema.

###  `modificar_fecha`

Permite cambiar la fecha de entrega de una tarea existente.

###  `ver_tareas`

Muestra todas las tareas registradas.

###  `eliminar_tarea`

Elimina una tarea por su nombre.

---

##  Manejo de Errores

El programa incluye errores personalizados:

* `NoEresElOwner`: acceso denegado
* `TareaNoExiste`: la tarea no fue encontrada

---

##  Seguridad

* Validación estricta del propietario
* Uso de PDAs para evitar colisiones
* Control de acceso en todas las operaciones sensibles

---

##  Ejemplo de uso (flujo)

1. Crear sistema
2. Registrar tareas
3. Consultar tareas
4. Modificar una tarea
5. Eliminar tarea

---

##  Autor

Proyecto desarrollado por:

**Carlos Alberto Perez Garcia**

---

## 📄 Licencia

Este proyecto es de uso educativo y forma parte de un bootcamp de desarrollo en Solana.

---
