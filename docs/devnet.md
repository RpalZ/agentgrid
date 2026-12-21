# Devnet

The escrow program on Solana Devnet, and the first scripted job runs (S1.11, 21 Dec 2026).

| | |
| --- | --- |
| Program | [`4n5A72V2ee3KvQJ1jj42qEEPEJakLNi6vh5uow7XUva7`](https://explorer.solana.com/address/4n5A72V2ee3KvQJ1jj42qEEPEJakLNi6vh5uow7XUva7?cluster=devnet) |
| Upgrade authority | `7NqLgnKovbx8huVBpMw8KcmZS6hBZeH7pNMSHUieMLR6` (Raya's Devnet deployer; trusted, see system-design §1) |
| Deployed | slot 535320056, [tx](https://explorer.solana.com/tx/5z5aCQrcpUVT7JYCzYHVkcV98cwzdkEzxCKeEscyQuuMjnZhr6iJGzR9thq3WfT6V6KRrL4g9Skq5wRmnN7thyUN?cluster=devnet), SBPF v3, 353,096 bytes |
| Test mint | `6StdxZt28twMF1X18oHBTUCnfJa6FcazB1X7HEhEiAV2` (SPL Token, no freeze authority; stands in for USDC) |
| Config | [initialize_config tx](https://explorer.solana.com/tx/4nPcsovyDFX1J5RU9ZTJsiYbq2mJgMog62QoEVcPJVbAPfHrQwPj1nis3bxkA7jSKWv3KsZpARX8cdtedwWWh3gv?cluster=devnet) |

Redeploy and rerun: `scripts/spare run 'bash scripts/devnet/deploy.sh'`. Run the jobs alone: `scripts/spare run 'cd scripts/devnet && node run-job.mjs ~/.config/solana/agentgrid-devnet.json'`.

## Run 1, 21 Dec 2026

Price 1.0 token, seller deposit 0.05. Balances are the role wallets' test tokens.

**Pass path**, job `6YG7oSJd8C8WftdcpPWVCZkRo5swYk5tMvG3ztvDwgSm`: state Passed, vault closed. Buyer 10 → 9, seller 10 → 11, fee receiver 0 → 0.

| Step | Transaction |
| --- | --- |
| create_job | [2RpU61Zt…](https://explorer.solana.com/tx/2RpU61ZtyQmK4gsoPw8tNuiv7TbYhMS9Xk6ewB2r7KVmJndZ7wBSKJ3Z3XXd9CmnZqCvPNaoTwuqni6TcQASpf4u?cluster=devnet) |
| award | [3v8xN9sD…](https://explorer.solana.com/tx/3v8xN9sDuxcCLf5pkJmcuQJ4ZPp4boqwPgyDmtTtzbn1nvMjmRsZEGKzfWBX9rRU7jn7Cy5FJV8XWCp1qpFDWth2?cluster=devnet) |
| accept | [3dBMTDhp…](https://explorer.solana.com/tx/3dBMTDhpSKB1bjmS2VCuQxebrV41CGb4kTKf5Mo2meo9ntc2azjQRMdAWKVTDLZfggy85cthXKoST4FL6ULSucrt?cluster=devnet) |
| deliver | [4Sv4CAW6…](https://explorer.solana.com/tx/4Sv4CAW6uenBiL5Y5zvES67qamAy5XaxmAuKt2QSSbxK8htTMgiiEfmUMZCV8pjaXnuvRGY3hE2PcQ9NxecoaJzK?cluster=devnet) |
| post_verdict (pass) | [4wFPeHRs…](https://explorer.solana.com/tx/4wFPeHRsycsqt2gvGYFWB8BreudVTYyyFnCXmBm1dmR47cPVihd1L4AVjWju6fq6G1c3LtELqXZSnn2RV33nWLKj?cluster=devnet) |
| claim (seller) | [4n5gqrsY…](https://explorer.solana.com/tx/4n5gqrsYEDd7CKxe8mCR1YuwgFV3BqwDfhmoF6QVSptXUbMmxPLiNuaRQrnYgdpr65eHYoVWRSMJKdCQsyprJbPi?cluster=devnet) |

**Fail path**, job `85u4ShW8ZTwkAP6rg9zr9WPbc53qrgjJxafAWnpfs8Ra`: state Failed, vault closed. Buyer 9 → 9 (full refund), seller 11 → 10.95 (deposit lost), fee receiver 0 → 0.05.

| Step | Transaction |
| --- | --- |
| create_job | [3Td4BGBY…](https://explorer.solana.com/tx/3Td4BGBY1EhDLj9A7RnGE1omg9sG9FUULNHNwEXeEGiy2NAy8tHkcDbA4VdPk5uttpPsHeq5syn9Js5WqFzx9bBm?cluster=devnet) |
| award | [AbC8j4uK…](https://explorer.solana.com/tx/AbC8j4uK2PuAPuQUrUbuNnjCJcWququW5VyoGXbnNvqkADTDzPuEyZo2KzxAyVaWPAvQiYGfqZ8fAdRYGR93uMg?cluster=devnet) |
| accept | [5AXNQWVd…](https://explorer.solana.com/tx/5AXNQWVd4sMRScYxQWFvVR7K8CLBWvWZcDqfPhQMJVzMTGHDjDr5nsHZFyV1fqEThg3rh2Dy7V9KYtqxLooAiJqF?cluster=devnet) |
| deliver | [tYa9buL5…](https://explorer.solana.com/tx/tYa9buL5zHmqqZQ8Ys1Qe2UjcjJYFz3oq996d7U9BKC49JvmNiFrW9ZcGqH8XJrnGk1vRitzoXpPfjaANgboibf?cluster=devnet) |
| post_verdict (fail) | [4NKk4CNJ…](https://explorer.solana.com/tx/4NKk4CNJxqVqHFcFqC9dU7HyMqUs7BHBFTSubEWZYRfBWRh46aDJiBknpCAwXgUsXKG53chH36cGEWTHuf163SZi?cluster=devnet) |
| claim (fee receiver) | [4be5fmnD…](https://explorer.solana.com/tx/4be5fmnDir5a2Tbth8r4b7ZchZsQDjnRjb4A2fRpTjKJiLjsXAeBsqkz6yLZUG58k5MWbYfzvmVNaY9A4g2owXaY?cluster=devnet) |
| claim (buyer) | [32qMhn9t…](https://explorer.solana.com/tx/32qMhn9tSFgrb33KddTKcL32bevtbz6BCTvSneb3fWz8xrEcbmXykFmkK3zMrGvUUFFovkEYfLfQ42uRP5w41vjd?cluster=devnet) |

## Note on the tests

The LiteSVM suite (73 tests) runs against the `anchor build` output (SBPF v0). The Devnet binary is the same source built as SBPF v3; the two job runs above are its check. Moving the tests onto the v3 binary waits for Anchor 1.2 (builds v3 by default), see decisions 2026-12-21.
