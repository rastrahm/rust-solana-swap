# Solana swap application architecture
_Exported on 2/3/2026 at 16:22:31 GMT-3 from Cursor (2.5.26)_

---

**User**

vamos a crear una aplicación, con un contrato en rust para solana, que sea un swap, el mismo me debe permitir mintear, traspasar dinero, donde el flujoe es, usuario compra con token a y yo le pago con token b, lo contrario, el usuario paga con token b, y yo retorno token a, lee los 2 archivos rust.cursorrules y solana.cursorrules, puedes tomar como ejemplo el proyecto ../solana_swap_2025, quiero ir paso a paso, explicandome la arquitectura y los comandos, no procedas aun, veamos la arquitectura

---

**Cursor**

Voy a leer los archivos de reglas y explorar el proyecto de ejemplo para entender la estructura antes de diseñar la arquitectura.

Perfecto, ya tengo toda la información necesaria. He leído ambos archivos de reglas y analizado completamente el proyecto de ejemplo `solana-swap-2025`. Ahora te presento la arquitectura propuesta.

---

**User**

iniciemos el proyecto, te recuerdo que es paso a paso

---

**Cursor**

Perfecto, vamos paso a paso. Empezamos con el **Paso 1: Inicializar el proyecto Anchor**.

Primero, voy a verificar que tienes Anchor y Solana CLI instalados y las versiones disponibles.

Antes de continuar, necesitamos instalar las herramientas necesarias. Actualmente tienes:

- **Rust**: rustc 1.93.0-nightly (OK)
- **Solana CLI**: No instalado
- **Anchor CLI**: No instalado
- **Node.js**: v12.22.12 (muy antigua, necesitamos v18+)
- **Yarn**: No instalado

Voy a verificar si tienes `nvm` para gestionar versiones de Node.

Bien, tienes `nvm` con varias versiones de Node. Vamos a proceder paso a paso. Te explico qué necesitamos instalar y por qué:

**Lo que vamos a hacer ahora:**

1. **Cambiar Node a v22** (tienes v12 por defecto, necesitamos v18+)
2. **Instalar Solana CLI** (herramientas para compilar y desplegar programas en Solana)
3. **Instalar Anchor CLI** (framework que simplifica el desarrollo

---

**User**

recuerda usar para node, nvm use v22 

---

**Cursor**

Entendido. Empecemos con el **Paso 1**: configurar el entorno e inicializar el proyecto.

Primero, activamos Node v22 y verificamos que todo esté listo.

Node v22.21.1 activo. Ahora verifiquemos si Solana CLI y Anchor están disponibles en alguna ruta.

No tienes Solana CLI ni Anchor instalados. Necesitamos instalarlos. Te explico lo que va a pasar:

**Paso 1.1 - Instalar Solana CLI**

Este es el toolkit oficial de Solana. Incluye el comando `solana` (para gestionar wallets, desplegar programas) y `solana-test-validator` (para ejecutar una blockchain local de prueba).

Solana CLI instalado. Ahora lo agregamos al PATH y verificamos la versión.

Solana CLI 3.0.15 instalado correctamente.

**Paso 1.2 - Configurar Solana para desarrollo local**

Configuramos Solana para que apunte a `localhost` (validador local) y generamos un keypair si no existe. Esto es necesario para que Anchor pueda compilar y testear.

Keypair generado. Ahora tu dirección local es `9jbUzfSbDoc7hdzVD5iNDwnu9A9MMtKAkC4dQsbyPGm4`.

**Paso 1.3 - Instalar Anchor CLI via AVM**

AVM (Anchor Version Manager) es la forma recomendada de instalar Anchor. Permite cambiar entre versiones fácilmente.

AVM instalado. Ahora instalamos Anchor v0.31.1 (la misma versión que usa el proyecto de ejemplo).

Anchor 0.31.1 activo. Ahora verifiquemos que Yarn esté disponible (Anchor lo necesita).

Perfecto. Ya tenemos todo el entorno listo. Hagamos un resumen:

| Herramienta | Versión |
|---|---|
| **Node.js** | v22.21.1 |
| **Yarn** | 1.22.22 |
| **Rust** | 1.93.0-nightly |
| **Solana CLI** | 3.0.15 |
| **Anchor CLI** | 0.31.1 |

---

**Paso 1.4 - Inicializar el proyecto Anchor**

Ahora creamos el proyecto. El comando `anchor init` genera la estructura base: programa Rust, tests TypeScript, configuraciones.

El proyecto se inicializó (el warning "Failed to install node modules" es cosmético, los paquetes se instalaron correctamente). Veamos la estructura generada.

Anchor generó el proyecto dentro de `solana-swap/solana-swap`. Veamos los archivos clave que generó automáticamente.

El **Paso 1 está completado**. Aquí tienes el resumen de lo que Anchor generó:

---

## Estructura generada por `anchor init`

```
solana-swap/solana-swap/
├── Anchor.toml              ← Config principal de Anchor
├── Cargo.toml               ← Workspace Rust (workspace members = programs/*)
├── package.json             ← Deps Node para tests (Anchor, Mocha, Chai)
├── tsconfig.json            ← Config TypeScript
├── programs/
│   └── solana-swap/
│       ├── Cargo.toml       ← Deps del programa (anchor-lang 0.31.1)
│       ├── Xargo.toml       ← Target BPF para Solana
│       └── src/
│           └── lib.rs       ← Entry point del programa (solo un "hello world")
├── tests/
│   └── solana-swap.ts       ← Tests TypeScript (vacío con ejemplo básico)
└── migrations/
    └── deploy.ts            ← Script de deploy (placeholder)
```

**Archivos clave que Anchor generó:**

- **`lib.rs`**: Tiene un `declare_id!` con el Program ID auto-generado (`3MLeixa...`) y una instrucción `initialize` de ejemplo que solo imprime un mensaje.
- **`Anchor.toml`**: Configurado para `localnet` con yarn como package manager.
- **`Cargo.toml` del programa**: Solo tiene `anchor-lang = "0.31.1"` como dependencia. Necesitaremos agregar `anchor-spl` para manejar tokens SPL.

---

**Siguiente paso (Paso 2):** Agregar la dependencia `anchor-spl` y crear la estructura modular del programa: módulo `state/` (con `MarketAccount`), módulo `errors.rs`, y módulo `instructions/`.

Te explico antes de proceder: vamos a dividir el `lib.rs` monolítico en módulos separados, lo cual es una buena práctica según las reglas de Solana que leímos ("Separate instructions into different modules if the program is large").

**Quieres que continúe con el Paso 2?**

---

**User**

si pasa al paso 2

---

**Cursor**

Perfecto, vamos con el **Paso 2: Crear la estructura modular y el estado del programa**.

Te explico lo que vamos a hacer:

1. **Agregar `anchor-spl`** al `Cargo.toml` del programa (necesario para manejar tokens SPL: mints, transfers, token accounts)
2. **Crear `state/market.rs`** con la struct `MarketAccount` (la cuenta PDA que almacena los datos del mercado)
3. **Crear `errors.rs`** con los errores personalizados del programa
4. **Crear `instructions/mod.rs`** como base para las instrucciones
5. **Actualizar `lib.rs`** para conectar todos los módulos
6. **Agregar `@solana/spl-token`** al `package.json` para los tests

Empecemos.

**2.1 - Agregar `anchor-spl` al Cargo.toml del programa:**

`anchor-spl` agregado. Esta crate nos da acceso a los tipos `Mint`, `Token`, `TokenAccount` y las funciones `transfer` para CPI con el Token Program de Solana.

**2.2 - Crear `state/market.rs`** (la struct que se almacena on-chain como PDA):

Te explico la struct `MarketAccount`:

- **`authority`** (Pubkey, 32 bytes): La wallet del admin que creó el mercado. Solo esta wallet puede cambiar el precio o agregar liquidez.
- **`token_mint_a`** y **`token_mint_b`** (Pubkey, 32 bytes c/u): Las direcciones de los mints de cada token. Estas se usan también como seeds del PDA.
- **`price`** (u64, 8 bytes): El precio con 6 decimales de precisión. Por ejemplo, `2_500_000` significa que 1 Token A = 2.5 Token B.
- **`decimals_a`** y **`decimals_b`** (u8, 1 byte c/u): Los decimales de cada token (normalmente 6 o 9), necesarios para ajustar la aritmética del swap.
- **`bump`** (u8, 1 byte): El bump seed del PDA, se guarda para no tener que recalcularlo.
- **`#[derive(InitSpace)]`**: Macro de Anchor que calcula automáticamente el espacio necesario para la cuenta.

**2.3 - Crear `state/mod.rs`** (exporta los módulos del state):

**2.4 - Crear `errors.rs`** (errores personalizados del programa):

Te explico los errores:

- **`Unauthorized`**: Se lanza si alguien que no es el authority intenta cambiar el precio o agregar liquidez.
- **`PriceNotSet`** / **`InvalidPriceForReverseSwap`**: Protegen contra división por cero en los cálculos.
- **`ZeroAmount`**: Evita que un usuario haga swap de 0 tokens.
- **`CalculationOverflow`**: Se lanza cuando `checked_mul` o `checked_div` retornan `None` (overflow).
- **`InsufficientLiquidity`**: Nuevo respecto al ejemplo - verifica que el vault tenga suficientes tokens antes de pagar.

**2.5 - Crear `instructions/mod.rs`** (vacío por ahora, lo iremos poblando):

**2.6 - Crear archivos placeholder para las instrucciones** (los implementaremos uno por uno en los siguientes pasos):

**2.7 - Actualizar `lib.rs`** para conectar todos los módulos:

**2.8 - Agregar `@solana/spl-token`** al package.json para los tests:

Ahora verifiquemos que compila correctamente con `anchor build`.

Hay un problema de compatibilidad con la toolchain de Solana. Esto es porque Solana CLI 3.0.x requiere una versión específica del compilador BPF. Vamos a resolverlo.

El problema es que Solana 3.0.15 necesita instalar las platform-tools (un compilador Rust especial para SBF). Vamos a intentar con `cargo-build-sbf` directamente, que se encargará de descargar lo necesario.

El problema es que `rustup` 1.26.0 es demasiado antiguo y no reconoce el formato de nombre de toolchain personalizado que usa Solana 3.0. Necesitamos actualizar rustup.

Ahora `rustup` está en 1.28.2, que soporta los nombres de toolchain personalizado de Solana. Intentemos compilar de nuevo.

El problema es que Solana CLI 3.0.15 usa platform-tools con Cargo 1.84.0 que no soporta `edition2024` que requieren algunas dependencias. Necesitamos usar Solana CLI 2.x que es compatible con Anchor 0.31.1. Vamos a instalar la versión estable 2.1.

Solana CLI 2.1.21 con platform-tools v1.43. Ahora debería compilar. Intentemos de nuevo.

El problema es una dependencia transitiva (`constant_time_eq v0.4.2`) que requiere Rust edition 2024 que el compilador SBF no soporta. Necesitamos fijar esta dependencia a una versión compatible. Vamos a agregar una restricción en el `Cargo.toml` del workspace.

Eso no va a funcionar con `[patch]` de esa forma. Déjame usar un enfoque diferente: voy a fijar `blake3` a una versión compatible.

Necesitamos fijar `blake3` a una versión más vieja que use `constant_time_eq` 0.3.x.

`blake3` bajó a 1.5.5 y `constant_time_eq` a 0.3.1. Ahora compilemos.

Ahora `indexmap` es la que necesita ser fijada. Esto pasa porque el compilador SBF de Solana 2.1 es rustc 1.79. Vamos a fijar las dependencias problemáticas.

Los problemas de dependencias son demasiados con Solana 2.1. Vamos a probar con Solana CLI 2.2 que tiene un compilador SBF más nuevo.

Platform-tools v1.47 (rustc más nuevo). Eliminemos el lock anterior y compilemos de nuevo.

Mismo problema con `constant_time_eq`. Necesitamos fijar `blake3` primero y luego compilar.

El proyecto **compiló exitosamente**. Veamos si el build generó el archivo `.so` del programa.

**El Paso 2 está completado.** El programa compila correctamente y el archivo `solana_swap.so` fue generado (327KB).

Veamos la estructura final del programa:

```
programs/solana-swap/src/
├── lib.rs                         ← Entry point: declare_id!, delega a instructions
├── errors.rs                      ← 7 errores personalizados (SwapError)
├── state/
│   ├── mod.rs                     ← Exporta MarketAccount
│   └── market.rs                  ← Struct MarketAccount (107 bytes on-chain)
└── instructions/
    ├── mod.rs                     ← Exporta todas las instrucciones
    ├── initialize_market.rs       ← Crea PDAs: market, vault_a, vault_b
    ├── set_price.rs               ← Cambia precio (con has_one = authority)
    ├── add_liquidity.rs           ← Deposita tokens A y/o B en vaults
    └── swap.rs                    ← Swap bidireccional A↔B con checked math
```

**Resumen de lo que construimos:**

- **`MarketAccount`**: Cuenta PDA que guarda authority, mints, precio, decimales y bump.
- **`initialize_market`**: Crea el mercado con 3 PDAs (market + 2 vaults).
- **`set_price`**: Solo el authority puede cambiar el precio. Usa `has_one`.
- **`add_liquidity`**: El authority deposita tokens en los vaults via CPI.
- **`swap`**: El usuario envía Token A y recibe Token B (o viceversa). Incluye validaciones de `amount > 0`, `price > 0`, overflow checks, y verificación de liquidez.

---

**Siguiente paso (Paso 3):** Escribir los tests en TypeScript para verificar que todo funciona: crear mercado, cambiar precio, agregar liquidez, swap A→B, swap B→A, y casos de error.

**Quieres continuar con el Paso 3?**

---

**User**

Antes de continuar, Cómo afecta el hecho que tengamos varios arcchivos en el rent de la red solana?

---

**Cursor**

Excelente pregunta. Esto es fundamental para entender los costos de operar en Solana. Te explico en detalle:

## Rent (Alquiler) en Solana

En Solana, **cada cuenta que almacena datos on-chain debe mantener un saldo mínimo de SOL** para estar "rent-exempt" (exenta de alquiler). Si una cuenta no tiene ese saldo mínimo, la red la elimina progresivamente.

Desde 2023, **Solana exige que todas las cuentas sean rent-exempt** al momento de crearse. Es decir, debes depositar el saldo mínimo de una vez y esos SOL quedan "bloqueados" mientras la cuenta exista.

## Costo por cuenta en nuestro programa

Cuando ejecutamos `initialize_market`, creamos **3 cuentas PDA** de una sola vez:

| Cuenta | Tamaño (bytes) | Rent-Exempt Aprox. |
|--------|----------------|---------------------|
| **MarketAccount** | 8 (discriminator) + 107 (datos) = **115 bytes** | ~0.00168 SOL |
| **Vault A** (TokenAccount) | **165 bytes** (tamaño fijo de SPL Token) | ~0.00204 SOL |
| **Vault B** (TokenAccount) | **165 bytes** (tamaño fijo de SPL Token) | ~0.00204 SOL |
| **Total** | **445 bytes** | **~0.00576 SOL** |

Ese costo (~0.006 SOL, que a precios actuales es centavos) lo paga el `authority` (el admin) porque en el struct `InitializeMarket` se especifica `payer = authority`.

## Implicaciones prácticas

**1. Es un costo fijo y único por mercado.**
Se paga una sola vez cuando se crea el mercado. No hay costos recurrentes.

**2. Los SOL son recuperables.**
Si cerraras las cuentas (por ejemplo, con una instrucción `close_market` que no tenemos pero podríamos agregar), los SOL bloqueados se devuelven al pagador.

**3. Los usuarios NO pagan rent por hacer swap.**
Los usuarios solo pagan la **transaction fee** (~0.000005 SOL por transacción). Las cuentas de los vaults ya existen.

**4. El usuario sí paga rent por sus TokenAccounts propias.**
Cada usuario necesita tener sus propias Associated Token Accounts (ATA) para Token A y Token B. Eso cuesta ~0.00204 SOL por cada ATA. Pero esto es responsabilidad del usuario (o del frontend que las crea), no del programa de swap.

## Comparación: archivo único vs. modular

Tu pregunta sobre "varios archivos" aplica a dos niveles:

- **Nivel de código Rust** (múltiples `.rs`): NO afecta nada on-chain. La modularidad en archivos es solo organización de código. Todo se compila en un solo `.so` que se despliega una vez.

- **Nivel de cuentas on-chain** (3 PDAs): Esto SÍ afecta el rent. Podríamos haber metido todo en una sola cuenta gigante (market + balances), pero separar los vaults como TokenAccounts independientes es la práctica estándar porque:
  - Permite que el Token Program de Solana gestione las transferencias
  - Es más seguro (cada vault tiene su propia validación de mint/authority)
  - Es compatible con el ecosistema SPL

## Resumen

El impacto real es **~0.006 SOL por mercado creado** (una sola vez). Para un proyecto de swap, esto es insignificante. La decisión de tener 3 cuentas PDA (market + 2 vaults) es el patrón estándar en Solana y el trade-off costo/seguridad es muy favorable.

---

Quieres continuar con el **Paso 3** (escribir los tests)?

---

**User**

si ve al paso 3

---

**Cursor**

Vamos con el **Paso 3: Escribir los tests en TypeScript**.

Te explico la estrategia de testing antes de escribir el código:

1. **Setup** (`before`): Crear mints, airdrops de SOL, token accounts y mintear tokens de prueba
2. **Test 1**: `initialize_market` - Crear el mercado y verificar que los datos se guardaron correctamente
3. **Test 2**: `set_price` - Cambiar el precio y verificar
4. **Test 3**: `add_liquidity` - Depositar tokens en los vaults y verificar balances
5. **Test 4**: `swap A→B` - Usuario envía Token A, recibe Token B según el precio
6. **Test 5**: `swap B→A` - Usuario envía Token B, recibe Token A (swap inverso)
7. **Test 6**: Error - Intentar swap con amount 0

Ahora escribo los tests completos. Cada test se ejecuta en secuencia y depende del anterior (primero creas el mercado, luego cambias precio, etc.).

Tests escritos. Te explico la estructura de cada test:

**Setup (`before`):**
- Airdrop 200 SOL al admin y al usuario (para pagar transacciones y rent)
- Crea Mint A y Mint B con 6 decimales
- Deriva las PDAs (market, vault_a, vault_b) usando `findProgramAddressSync`
- Crea las Associated Token Accounts para ambos actores
- Mintea 1,000,000 tokens de cada tipo al admin y al usuario

**Tests:**

| # | Test | Qué verifica |
|---|------|-------------|
| 1 | `initialize_market` | Que los datos del market se guardaron bien (authority, mints, price, decimals, bump) |
| 2 | `set_price` | Que el precio se actualizó a 2.5 |
| 3 | `add_liquidity` | Que los vaults tienen 1000 tokens cada uno y el admin perdió esa cantidad |
| 4 | `swap A→B` | 100 Token A enviados → 250 Token B recibidos (100 * 2.5) |
| 5 | `swap B→A` | 250 Token B enviados → 100 Token A recibidos (250 / 2.5) |
| 6 | Error: amount 0 | Verifica que lanza error `ZeroAmount` |
| 7 | Error: no autorizado | Verifica que lanza error `ConstraintHasOne` al intentar cambiar precio sin ser authority |

---

**Quieres que proceda al Paso 4** (ejecutar `anchor test` para ver si pasan todos)?

---

**User**

si ejecuta el paso 4 y muestrame los resultado

---

**Cursor**

Vamos con el **Paso 4: Compilar y ejecutar los tests**.

El comando `anchor test` hace 3 cosas automáticamente:
1. Compila el programa (`anchor build`)
2. Levanta un validador local de Solana (`solana-test-validator`)
3. Ejecuta los tests de TypeScript

**Los 7 tests pasaron exitosamente.** Aquí tienes el resumen de los resultados:

```
  solana-swap
    ✔ Debería inicializar el mercado (409ms)
    ✔ Debería actualizar el precio a 2.5 (403ms)
    ✔ Debería agregar liquidez (1000 Token A + 1000 Token B) (409ms)
    ✔ Debería hacer swap A→B: 100 Token A → 250 Token B (precio 2.5) (404ms)
    ✔ Debería hacer swap B→A: 250 Token B → 100 Token A (precio 2.5) (406ms)
    ✔ Debería fallar al hacer swap con amount 0
    ✔ Debería fallar si un usuario no autorizado intenta cambiar el precio

  7 passing (7s)
```

**Flujo verificado con números reales:**

| Operación | Token A del Usuario | Token B del Usuario |
|-----------|--------------------|--------------------|
| Inicio | 1,000,000 | 1,000,000 |
| Swap A→B (envía 100 A) | 999,900 | 1,000,250 (+250 B) |
| Swap B→A (envía 250 B) | 1,000,000 (+100 A) | 1,000,000 |

La matemática cuadra perfectamente:
- **A→B**: 100 tokens * precio 2.5 = **250 Token B** recibidos
- **B→A**: 250 tokens / precio 2.5 = **100 Token A** recibidos
- Después de ida y vuelta, el usuario vuelve a sus balances originales

Los tests de error también funcionan:
- Swap con amount 0 lanza **"La cantidad debe ser mayor que cero"**
- Usuario no autorizado cambiando precio lanza **"A has one constraint was violated"**

---

**Todos los pasos del plan están completados.** El proyecto de swap en Solana está funcional con:

- Programa Rust modular con 4 instrucciones: `initialize_market`, `set_price`, `add_liquidity`, `swap`
- Swap bidireccional A↔B con aritmética segura (`checked_mul`/`checked_div`)
- 7 tests pasando (incluyendo casos de error)
- Validaciones de seguridad: `has_one`, `require!`, verificación de liquidez

Quieres que agreguemos algo más? Por ejemplo: una instrucción `close_market` para recuperar el rent, un `withdraw_liquidity`, o desplegar en devnet?

---

**User**

explicame algo, como lib.rs llama a los componentes como por ejemplo instruccions

---

**Cursor**

Buena pregunta. Déjame leer los archivos clave para mostrarte el flujo exacto.

Te lo explico con un diagrama del flujo de resolución de módulos:

```mermaid
graph TD
    subgraph librs [lib.rs - Entry Point]
        A["pub mod instructions;"]
        B["use instructions::*;"]
        C["#[program] mod solana_swap"]
        D["fn initialize_market(ctx)"]
        E["instructions::initialize_market::initialize_market(ctx, ...)"]
    end

    subgraph instructionsMod [instructions/mod.rs - Hub de Instrucciones]
        F["pub mod initialize_market;"]
        G["pub mod set_price;"]
        H["pub mod add_liquidity;"]
        I["pub mod swap;"]
        J["pub use initialize_market::*;"]
    end

    subgraph initFile [instructions/initialize_market.rs]
        K["pub fn initialize_market(...)"]
        L["pub struct InitializeMarket"]
    end

    A -->|"Rust busca instructions/mod.rs"| F
    B -->|"Trae todo lo público al scope"| J
    J -->|"Re-exporta InitializeMarket struct"| L
    D -->|"Usa InitializeMarket en Context gracias al use *"| L
    E -->|"Llama a la función con ruta completa"| K
```

## La cadena de llamadas paso a paso

### Paso 1: `lib.rs` declara los módulos

```3:5:solana-swap/programs/solana-swap/src/lib.rs
pub mod errors;
pub mod instructions;
pub mod state;
```

Cuando Rust ve `pub mod instructions;`, busca uno de dos:
- Un archivo `instructions.rs`
- Un archivo `instructions/mod.rs` (nuestro caso)

Esto hace que todo lo que esté dentro de `instructions/` sea parte del árbol del programa.

### Paso 2: `instructions/mod.rs` declara y re-exporta

```1:9:solana-swap/programs/solana-swap/src/instructions/mod.rs
pub mod initialize_market;
pub mod set_price;
pub mod add_liquidity;
pub mod swap;

pub use initialize_market::*;
pub use set_price::*;
pub use add_liquidity::*;
pub use swap::*;
```

Aquí pasan **dos cosas**:

1. **`pub mod initialize_market;`** - Declara que existe el archivo `initialize_market.rs` y lo incorpora al módulo.

2. **`pub use initialize_market::*;`** - Re-exporta todo lo público de ese archivo al nivel de `instructions`. Esto es clave porque permite que desde `lib.rs` se acceda a `InitializeMarket` (la struct) sin escribir la ruta completa.

### Paso 3: `lib.rs` importa todo al scope

```7:7:solana-swap/programs/solana-swap/src/lib.rs
use instructions::*;
```

Gracias a la cadena de re-exports, esta línea trae al scope de `lib.rs`:
- `InitializeMarket` (struct de cuentas)
- `SetPrice` (struct de cuentas)
- `AddLiquidity` (struct de cuentas)
- `Swap` (struct de cuentas)

**Las funciones NO se importan con `use *`** porque están dentro de `#[program]` que usa `super::*`. Por eso las llamamos con ruta completa.

### Paso 4: Las funciones en `lib.rs` son "wrappers" delgados

```20:28:solana-swap/programs/solana-swap/src/lib.rs
    pub fn initialize_market(
        ctx: Context<InitializeMarket>,
        price: u64,
        decimals_a: u8,
        decimals_b: u8,
        bump: u8,
    ) -> Result<()> {
        instructions::initialize_market::initialize_market(ctx, price, decimals_a, decimals_b, bump)
    }
```

Hay dos cosas con nombre diferente aquí:

- **`Context<InitializeMarket>`** usa la **struct** `InitializeMarket` (importada con `use instructions::*`). Anchor usa esta struct para validar las cuentas ANTES de ejecutar la función.

- **`instructions::initialize_market::initialize_market(...)`** llama a la **función** con ruta completa: módulo `instructions` → submódulo `initialize_market` → función `initialize_market`.

### Paso 5: El archivo de la instrucción usa `crate::` para acceder al state

```4:4:solana-swap/programs/solana-swap/src/instructions/initialize_market.rs
use crate::state::MarketAccount;
```

`crate::` significa "la raíz de este programa" (es decir, `lib.rs`). Desde ahí navega a `state` → `MarketAccount`.

## Resumen visual

```
lib.rs                          ← "Recepción": recibe la llamada de Solana
  ├── pub mod state             ← Declara el módulo state/
  │     └── mod.rs              ← Re-exporta MarketAccount
  │           └── market.rs     ← Define MarketAccount (datos on-chain)
  ├── pub mod errors            ← Define SwapError
  └── pub mod instructions      ← Declara el módulo instructions/
        └── mod.rs              ← Re-exporta structs y funciones
              ├── initialize_market.rs  ← fn + struct InitializeMarket
              ├── set_price.rs          ← fn + struct SetPrice
              ├── add_liquidity.rs      ← fn + struct AddLiquidity
              └── swap.rs               ← fn + struct Swap
```

La idea es que **`lib.rs` es solo un despachador**: recibe la llamada de la red de Solana, Anchor valida las cuentas usando la struct (ej. `InitializeMarket`), y luego delega la lógica real a la función en el archivo correspondiente. Esto mantiene `lib.rs` limpio y cada instrucción aislada en su propio archivo.

