# Solana Swap

Programa de intercambio (swap) de tokens SPL en Solana, construido con Anchor Framework.

Permite crear un mercado entre dos tokens (Token A y Token B) con precio fijo configurable, donde los usuarios pueden hacer swap en ambas direcciones.

## Arquitectura

```
programs/solana-swap/src/
├── lib.rs                         # Entry point del programa
├── errors.rs                      # Errores personalizados (SwapError)
├── state/
│   ├── mod.rs
│   └── market.rs                  # MarketAccount (PDA con datos del mercado)
└── instructions/
    ├── mod.rs
    ├── initialize_market.rs       # Crea el mercado + vaults
    ├── set_price.rs               # Actualiza el precio (solo authority)
    ├── add_liquidity.rs           # Deposita tokens en los vaults
    └── swap.rs                    # Swap bidireccional A↔B
```

## Instrucciones del Programa

| Instrucción | Quién la ejecuta | Descripción |
|---|---|---|
| `initialize_market` | Admin | Crea el mercado (PDA) y los dos vaults de tokens |
| `set_price` | Admin | Actualiza el precio de intercambio |
| `add_liquidity` | Admin | Deposita Token A y/o Token B en los vaults |
| `swap` | Cualquier usuario | Intercambia tokens A→B o B→A según el precio |

## Cuentas PDA

- **MarketAccount**: `seeds = ["market", mint_a, mint_b]` — Almacena authority, precio, decimales y bump.
- **Vault A**: `seeds = ["vault_a", market]` — TokenAccount que guarda la liquidez de Token A.
- **Vault B**: `seeds = ["vault_b", market]` — TokenAccount que guarda la liquidez de Token B.

## Fórmula del Swap

El precio se almacena con 6 decimales de precisión (`PRICE_DECIMAL_FACTOR = 10^6`).

- **A → B**: `amount_b = amount * price * 10^decimals_b / (PRICE_FACTOR * 10^decimals_a)`
- **B → A**: `amount_a = amount * PRICE_FACTOR * 10^decimals_a / (price * 10^decimals_b)`

Toda la aritmética usa `u128` con `checked_mul` / `checked_div` para prevenir overflows.

## Requisitos

- Rust (nightly)
- Solana CLI 2.2.x
- Anchor CLI 0.31.1
- Node.js v18+ (recomendado v22)
- Yarn

## Instalación

```bash
# Clonar e instalar dependencias
cd solana-swap
yarn install

# Configurar Solana para desarrollo local
solana config set --url localhost
```

## Compilar

```bash
anchor build
```

## Ejecutar Tests

```bash
anchor test
```

Los tests cubren:

1. Inicialización del mercado
2. Actualización de precio
3. Agregar liquidez
4. Swap A→B (100 Token A → 250 Token B con precio 2.5)
5. Swap B→A (250 Token B → 100 Token A con precio 2.5)
6. Error al hacer swap con amount 0
7. Error al cambiar precio sin ser authority

## Stack Tecnológico

- **Solana** — Blockchain de alto rendimiento
- **Anchor 0.31.1** — Framework para programas de Solana
- **SPL Token** — Estándar de tokens fungibles en Solana
- **TypeScript + Mocha + Chai** — Testing
