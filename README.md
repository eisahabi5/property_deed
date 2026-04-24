# Project Title

Property Deed – A Soroban Smart Contract for Real Estate Deed Ownership on Stellar

## Project Vision

This project demonstrates **real estate deed ownership management** on the Stellar blockchain using Soroban smart contracts. It provides:
- How to write a Soroban smart contract in Rust for property management
- How to manage persistent storage for property records
- How to handle owner authentication and authorization in smart contracts
- How to deploy and interact with contracts on Stellar Testnet

The goal is to provide a secure, transparent solution for managing property deeds on-chain.

---

## Description

A Soroban smart contract that enables **real estate deed ownership** management on Stellar. The contract allows:
- Admin to register properties with owner and location details
- Property owners to transfer deeds to new owners
- Anyone to query property information and ownership status

Designed for learning Soroban contract development and exploring real-world blockchain applications.

---

## Features

### 1. Property Registration
- Admin can register new properties with unique IDs
- Each property stores owner address and location string
- On-chain tracking of all registered properties

### 2. Deed Transfer
- Only the current owner can transfer a property deed
- Owner authentication required via `require_auth`
- Full on-chain transfer history (via blockchain state)

### 3. Property Queries
- Get property details: owner and location
- Get current owner of any property
- Public read access for all property data

### 4. Beginner-Friendly
- Clear, readable Rust code for Soroban
- Minimal, working example for learning

### 5. On-chain Transparency
- All property records stored permanently on blockchain
- Anyone can verify ownership and transaction history

---

## Contract Functions

| Function | Description | Auth Required |
|----------|-------------|---------------|
| `init(admin)` | Initialize contract with admin address | No |
| `register_property(property_id, owner, location)` | Admin registers a new property | Admin |
| `transfer_deed(property_id, new_owner)` | Owner transfers deed to new owner | Current Owner |
| `get_property(property_id)` | Get property owner and location | No |
| `get_owner(property_id)` | Get current property owner | No |

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CBONLK6ZUMDUWXLHZJJPGKXFA5SXFNHGI3YPKQGU53LPEPGHDUOA5VML](https://stellar.expert/explorer/testnet/tx/cc75c62437d1c947f4c69f85829ca1c0048ed2cbd885c3577bb8d2f6a538aaad)

![screenshot](https://i.ibb.co/Y4wNGJSp/image.png)

---

## Future Scopes

### 1. Property Metadata
- Add detailed property information (square footage, bedrooms, etc.)
- Support for IPFS storage of property documents

### 2. Multi-step Transfers
- Add transfer approval workflow
- Include transfer fees and commission handling

### 3. Foreclosure Support
- Allow admin (or authorized parties) to reclaim property for non-payment
- Add lien management functionality

### 4. Frontend dApp
- Build a simple web interface using React or plain HTML/JS for easier user interaction
- Property browsing and search functionality

### 5. Governance
- Add a governance mechanism for property disputes
- Allow token holders to vote on policy changes

### 6. Integration with Identity
- Integrate with Stellar's identity solutions
- Support for verified ownership claims

---

## Profile

- **Name:** :eisahabi5
