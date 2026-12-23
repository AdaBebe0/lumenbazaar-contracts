# Test Token Contract

`test-token` is a local utility contract for LumenBazaar contract tests. It is
not part of the production capped-session payment path.

It implements only the helper surface needed for local tests:

- one-time admin initialization
- admin-only minting
- admin-only authorization revocation and restoration (`revoke_authorization`,
  `restore_authorization`, `is_authorized`), enforced on transfers and mints
- holder-authorized transfers
- balance inspection
- static token metadata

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

## Authorization revocation (utility-only)

`revoke_authorization(account)` and `restore_authorization(account)` require the admin and flip a per-account flag, similar to a Stellar Asset Contract authorization flag, for synthetic test assets only. A revoked account cannot send, receive or be minted to (`AccountNotAuthorized`, 7); balances and total supply are never modified by revoking or restoring. Both calls return `true` when the state changed and `false` as a deterministic no-op when it already matched, emitting `AuthorizationRevoked` or `AuthorizationRestored` only on a change. This is not a production compliance control, and the token remains utility-only and must not be deployed to production networks.
