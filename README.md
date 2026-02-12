# Solana Bonds 
The **Solana Bonds** program is designed to provide a permissionless primitive for protocols or communities wishing to issue composable *liquid staked* bonds on Solana. Any protocol can launch its own bond vault with just two instructions: `create_vault` + `initialize`.

## Features

- **Secured Deposits** – only the depositor has authority to manage their funds
- **Liquid Receipt Token** – a minted token representing deposited principal and accrued yield
- **Public Target Rate** – treasury-defined interest rate that governs depositor yield
- **Interest Pool** – a one-way distribution pool; accrued yield cannot be clawed back or reduced
- **Zero Fees** - the program charges zero fees for both treasurers and depositors

## How to build a project
```rs
anchor build
```

## How to run tests
```rs
anchor test
```
