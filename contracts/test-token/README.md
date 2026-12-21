# Test Token Contract

`test-token` is a local utility contract for LumenBazaar contract tests. It is
not part of the production capped-session payment path.

It implements only the helper surface needed for local tests:

- one-time admin initialization
- admin-only minting
- holder-authorized transfers
- balance inspection
- static token metadata

## Transfer event

Each successful `transfer`, including a transfer to the sender, publishes one
[SEP-41](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)
event, so tests can decode LBT movements the same way they decode Stellar Asset
Contract movements:

| Part | Value |
| --- | --- |
| Topic 0 | `Symbol("transfer")` |
| Topic 1 | `from` address |
| Topic 2 | `to` address |
| Data | `amount` as `i128` |

A rejected transfer (non-positive amount, insufficient balance or missing
authorization) publishes nothing. `mint` publishes no event, so transfer events
alone do not reconstruct balances or supply. Muxed destinations are not
supported. This is test-utility compatibility only, not a claim that LBT is a
complete SEP-41 token.

## Supply conservation

`total_supply` equals the sum of all balances and the sum of successful mints,
never exceeds `mint_ceiling`, and is unchanged by transfers and by rejected
calls. `src/test.rs` checks this after every step of seeded sequences of valid
and boundary `mint` and `transfer` calls, so failures replay from the seed and
step in the assertion message. These properties describe the utility token only
and are not assumptions about production assets.

Production `upto-session` deployments should use the Stellar Asset Contract for
the configured SEP-41 asset. The token's symbol is LBT; it is a custom
test-only token and is not USDC. `scripts/check-test-token-guard.mjs` rejects
any deployment manifest or release artifact list that includes `test-token`
under a pubnet, production, unknown or missing network label, and runs in CI and
in the testnet WASM release workflow. Local and testnet use is unaffected (see
"Test-token release guard" in `deployments/README.md`). This package exists so workspace tests can exercise
local token behavior without depending on external token state.

The opt-in `testutils` feature also exports an adversarial token harness with
failed-transfer, false-balance, partial-transfer, and nested-callback modes. It
is compiled only for host-side security tests and is not present in the default
test-token WASM build.
