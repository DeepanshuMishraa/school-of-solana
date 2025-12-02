# Project Description

**Deployed Frontend URL:** [TODO: Link to your deployed frontend]

**Solana Program ID:** 3vsCLZj4ACRSXBqKd8DLfunaMsPG26CXBC19ApzNKksp

## Project Overview

### Description
Shaft is a decentralized NFT marketplace built on Solana that enables creators to mint, list, and trade digital art as NFTs. The platform implements a secure escrow-based trading system where NFTs are held in program-controlled vaults during listings, ensuring safe and trustless transactions. Users can create their own NFTs by uploading artwork with metadata stored on decentralized storage, list them at custom prices in SOL, and browse a curated marketplace of available NFTs. The dApp integrates a full-stack architecture with a Next.js frontend, Express.js backend with PostgreSQL database for metadata indexing, and Anchor-based smart contracts for on-chain escrow management.

### Key Features

- **NFT Creation & Minting**: Upload artwork, add metadata (title, description, symbol), and mint NFTs using Metaplex Token Metadata standard
- **Secure Escrow Listings**: List NFTs for sale at custom prices with automatic escrow vault creation to hold the NFT safely
- **Marketplace Browsing**: Explore all listed NFTs in a responsive grid layout with real-time data from the backend API
- **Instant Trading**: Buy NFTs with one-click transactions that automatically transfer ownership and SOL payment
- **Wallet Integration**: Connect Solana wallets to manage your NFTs and execute transactions
- **Metadata Storage**: NFT images and metadata are stored on AWS S3 with public access URLs
- **Transaction History**: All listings and purchases emit on-chain events for tracking and verification
  
### How to Use the dApp

1. **Connect Wallet**: Click the wallet button in the navigation bar and connect your Solana wallet (Phantom, Solflare, etc.)
2. **Create an NFT**: 
   - Navigate to the "Create" page
   - Upload your artwork image
   - Enter title, symbol, description, and price in SOL
   - Click "Create NFT" and approve the minting transaction
   - Approve the listing transaction to put your NFT on the marketplace
3. **Browse Marketplace**:
   - Visit the "Explore" page to see all listed NFTs
   - Click on any NFT card to view detailed information
4. **Purchase an NFT**:
   - On the NFT detail page, click "Buy Now"
   - Approve the transaction to transfer SOL and receive the NFT
   - The NFT ownership will automatically transfer to your wallet

## Program Architecture

The Shaft program implements a secure escrow-based NFT marketplace using Anchor framework. The architecture consists of two main instructions that manage the lifecycle of NFT listings through PDA-based escrow accounts. When a user lists an NFT, the program creates an escrow account and vault to hold the NFT safely until purchase. The buyer instruction handles the atomic swap of SOL payment to the seller and NFT transfer to the buyer, with automatic cleanup of escrow accounts.

### PDA Usage

The program uses Program Derived Addresses to create deterministic escrow accounts for each NFT listing.

**PDAs Used:**
- **Escrow Account PDA**: Derived from seeds `[b"escrow", maker_pubkey, mint_nft_pubkey]`
  - Purpose: Stores listing information (maker, mint address, price, bump) and acts as the authority for the vault token account
  - Ensures each combination of seller and NFT mint has a unique escrow account
  - The PDA's authority allows the program to transfer NFTs from the vault during purchase

### Program Instructions

**Instructions Implemented:**

- **list_nft**: Creates an escrow listing for an NFT
  - Initializes an escrow PDA account to store listing details (maker, mint, price)
  - Creates an associated token account (vault) owned by the escrow PDA
  - Transfers the NFT (1 token with 0 decimals) from maker's ATA to the vault
  - Emits a `ListingCreated` event with listing details
  - Validates that the maker owns the NFT and has proper token accounts

- **buy**: Purchases a listed NFT from escrow
  - Transfers SOL payment from buyer (taker) to seller (maker)
  - Creates buyer's associated token account for the NFT mint
  - Uses PDA seeds to sign the transfer of NFT from vault to buyer's ATA
  - Closes the vault token account, returning rent to the maker
  - Closes the escrow account, returning rent to the maker
  - Emits a `ListingFinished` event with transaction details
  - Validates escrow ownership and prevents self-purchase

### Account Structure

```rust
#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub maker: Pubkey,    // The wallet address that created this listing
    pub mint_nft: Pubkey, // The mint address of the NFT being sold
    pub price: u64,       // The sale price in lamports (SOL)
    pub bump: u8,         // The bump seed for PDA derivation
}
```

**Events Emitted:**

```rust
#[event]
pub struct ListingCreated {
    pub maker: Pubkey,      // Seller's wallet address
    pub mint_nft: Pubkey,   // NFT mint address
    pub price: u64,         // Listing price in lamports
    pub escrow: Pubkey,     // Escrow account address
}

#[event]
pub struct ListingFinished {
    pub maker: Pubkey,      // Seller's wallet address
    pub taker: Pubkey,      // Buyer's wallet address
    pub mint_nft: Pubkey,   // NFT mint address
    pub price: u64,         // Final sale price in lamports
}
```

### Additional Notes for Evaluators

**Technical Stack:**
- **Smart Contract**: Anchor framework with Solana Program Library (SPL Token)
- **Frontend**: Next.js 15 with TypeScript, Tailwind CSS, shadcn/ui components, and Framer Motion animations
- **Backend**: Express.js with Bun runtime, Prisma ORM, PostgreSQL database
- **Storage**: AWS S3 for NFT images and metadata JSON files
- **Wallet**: Solana Wallet Adapter for multi-wallet support

**Key Implementation Details:**
- NFTs are minted using Metaplex Token Metadata Program with proper metadata URI references
- Escrow system uses CPI (Cross-Program Invocation) for secure token transfers
- Backend indexes NFT data for fast marketplace queries without on-chain reads
- Frontend uses React Query for optimized data fetching and caching
- The program supports Token-2022 interface for future compatibility

**Security Considerations:**
- PDAs ensure only the program can control escrowed NFTs
- Account validation using Anchor constraints (has_one, seeds verification)
- Atomic transactions prevent partial state updates
- Rent reclamation to maker ensures no SOL loss from listing