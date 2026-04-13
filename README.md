# Steller
# 🧾 Smart Wills – Decentralized Inheritance Contract

## 📖 Project Description
<img width="1789" height="745" alt="image" src="https://github.com/user-attachments/assets/317de18f-a1c1-443e-b6ae-74e5a7135c4c" />

Smart Wills is a decentralized smart contract built on the Stellar Soroban platform that enables users to securely define and automate the transfer of their digital assets to a chosen beneficiary.

Using blockchain technology, this contract removes the need for intermediaries such as banks or legal services, ensuring a transparent, tamper-proof, and trustless inheritance system.

---

## ⚙️ What It Does

* Allows users to create a digital will on-chain
* Stores beneficiary details, asset amount, and unlock conditions
* Prevents unauthorized or premature claims
* Enables beneficiaries to claim assets after conditions are met
* Automatically deletes the will after execution

---

## ✨ Features

### 🔐 Trustless & Decentralized

No intermediaries required — fully controlled by smart contract logic.

### ⏳ Time-Locked Execution

Assets are locked until a predefined timestamp.

### 👤 Secure Beneficiary Access

Only the designated beneficiary can claim the assets.

### 📦 Immutable Storage

All will data is securely stored on-chain.

### ♻️ One-Time Execution

The will is removed after it is successfully claimed.

### 🚀 Permissionless

Anyone can create a will without admin approval.

---

## 🛠️ Contract Functions

### `create_will(owner, beneficiary, amount, unlock_time)`

Creates a new will.

**Parameters:**

* `owner` – Address of the creator
* `beneficiary` – Address receiving assets
* `amount` – Amount to transfer
* `unlock_time` – Unix timestamp

---

### `claim(owner, claimant)`

Allows the beneficiary to claim assets.

**Validations:**

* Caller must be the beneficiary
* Current time must be greater than or equal to unlock time

**Actions:**

* Transfers assets (token integration required)
* Deletes the will from storage

---

## 🔗 Deployed Smart Contract
https://stellar.expert/explorer/testnet/contract/CDXM26WX4R7CPNW5LYIUB2AMSBWYJYL2FV7V7AEMEUJ7UXSHC275OU7N
**Contract Address:**

```
CDXM26WX4R7CPNW5LYIUB2AMSBWYJYL2FV7V7AEMEUJ7UXSHC275OU7N
```

*(You can view this contract using a Stellar explorer or Soroban dashboard.)*

---

## 🧪 Example Workflow

1. A user creates a will specifying:

   * Beneficiary address
   * Amount
   * Unlock timestamp
2. The contract securely stores the will
3. After the unlock time, the beneficiary calls `claim()`
4. Assets are transferred and the will is removed

---

## 🚧 Future Improvements

* Multi-beneficiary support
* Token integration (XLM, USDC, custom tokens)
* Revocable / updatable wills
* Oracle-based external condition triggers
* Identity verification integration

---

## 🧑‍💻 Tech Stack

* Soroban Smart Contracts (Rust)
* Stellar Blockchain

---

## 📜 License

MIT License

---

## 🤝 Contribution

Contributions are welcome! Feel free to fork the project and submit pull requests.

---
