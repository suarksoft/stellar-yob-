# 🚀 StellarPaySplit

**Grup harcamalarını paylaş, Stellar ile saniyeler içinde öde.**

StellarPaySplit, arkadaş grupları, ev arkadaşları veya seyahat grupları için harcama takibi ve ödeme yapma işlemlerini kolaylaştıran, Stellar blockchain üzerinde çalışan bir Web3 uygulamasıdır.

![Stellar](https://img.shields.io/badge/Stellar-Testnet-blue)
![Next.js](https://img.shields.io/badge/Next.js-16-black)
![Soroban](https://img.shields.io/badge/Soroban-Smart%20Contract-purple)
![License](https://img.shields.io/badge/License-MIT-green)

---

## 📋 İçindekiler

- [Özellikler](#-özellikler)
- [Demo](#-demo)
- [Teknoloji Yığını](#-teknoloji-yığını)
- [Kurulum](#-kurulum)
- [Kullanım](#-kullanım)
- [Smart Contract](#-smart-contract)
- [Proje Yapısı](#-proje-yapısı)
- [API Referansı](#-api-referansı)
- [Katkıda Bulunma](#-katkıda-bulunma)
- [Lisans](#-lisans)

---

## ✨ Özellikler

### 💸 Harcama Yönetimi
- Grup oluşturma ve üye ekleme
- Harcama kaydetme (kim ödedi, kimler katıldı)
- Otomatik borç hesaplama algoritması
- Minimal işlem sayısı ile settlement

### 🔐 Stellar Entegrasyonu
- **Freighter Wallet** ile gerçek cüzdan bağlantısı
- Stellar Testnet üzerinde gerçek ödemeler
- XLM ile anında settlement
- Transaction geçmişi takibi

### 🎨 Modern Arayüz
- Responsive tasarım (mobil uyumlu)
- Dark/Light mode desteği
- Gerçek zamanlı bakiye görüntüleme
- Kolay kullanımlı UI/UX

---

## 🎮 Demo

**Canlı Demo:** [https://stellar-paysplit.vercel.app](https://stellar-paysplit.vercel.app)

### Ekran Görüntüleri

| Ana Sayfa | Uygulama | Ödeme |
|-----------|----------|-------|
| ![Home](docs/screenshots/home.png) | ![App](docs/screenshots/app.png) | ![Payment](docs/screenshots/payment.png) |

---

## 🛠 Teknoloji Yığını

### Frontend
| Teknoloji | Açıklama |
|-----------|----------|
| [Next.js 16](https://nextjs.org/) | React framework |
| [TypeScript](https://www.typescriptlang.org/) | Tip güvenliği |
| [Tailwind CSS](https://tailwindcss.com/) | Utility-first CSS |
| [Radix UI](https://www.radix-ui.com/) | Headless UI bileşenleri |
| [Shadcn/ui](https://ui.shadcn.com/) | UI component library |

### Blockchain
| Teknoloji | Açıklama |
|-----------|----------|
| [Stellar SDK](https://stellar.github.io/js-stellar-sdk/) | Stellar blockchain entegrasyonu |
| [Freighter API](https://www.freighter.app/) | Wallet bağlantısı |
| [Soroban](https://soroban.stellar.org/) | Smart contract platformu |
| [Rust](https://www.rust-lang.org/) | Smart contract dili |

---

## 🚀 Kurulum

### Gereksinimler

- Node.js 18+
- npm veya yarn
- Rust (smart contract için)
- Soroban CLI
- [Freighter Wallet](https://www.freighter.app/) browser extension

### 1. Repository'yi Klonla

```bash
git clone https://github.com/yourusername/stellar-paysplit.git
cd stellar-paysplit
```

### 2. Frontend Kurulumu

```bash
cd frontend
npm install
npm run dev
```

Frontend http://localhost:3000 adresinde çalışacaktır.

### 3. Smart Contract Kurulumu (Opsiyonel)

```bash
cd stellar-contract

# Rust ve Soroban kurulumu
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli --features opt

# Contract build
cargo build --target wasm32-unknown-unknown --release

# Test
cargo test
```

---

## 📖 Kullanım

### 1. Cüzdan Bağlantısı

1. [Freighter Wallet](https://www.freighter.app/) extension'ını yükleyin
2. Testnet moduna geçin (Settings → Network → TESTNET)
3. Uygulamada "Connect Wallet" butonuna tıklayın
4. Freighter'da bağlantıyı onaylayın

### 2. Hesabı Fonlama (Testnet)

Testnet'te XLM almak için:

```bash
# Friendbot ile ücretsiz 10,000 XLM alın
curl "https://friendbot.stellar.org?addr=YOUR_PUBLIC_KEY"
```

Veya uygulama içindeki "Fund Account" butonunu kullanın.

### 3. Grup Oluşturma ve Harcama Ekleme

1. **Üye Ekle:** Stellar adresleri ile grup üyelerini ekleyin
2. **Harcama Kaydet:** Kim ödedi, ne kadar, kimler katıldı bilgilerini girin
3. **Settlement:** "Settle on Stellar" ile ödemeyi başlatın
4. **Onay:** Freighter'da işlemi onaylayın

---

## 📜 Smart Contract

### Contract Özellikleri

```rust
// Grup oluşturma
create_group(group_id, admin) -> GroupId

// Üye ekleme
add_member(group_id, member_address, name) -> bool

// Harcama ekleme
add_expense(group_id, expense_id, payer, amount, participants) -> bool

// Settlement hesaplama
calculate_settlements(group_id) -> Vec<Settlement>
```

### Deploy (Testnet)

```bash
cd stellar-contract

# Hesap oluştur ve fonla
soroban keys generate --global deployer --network testnet

# Deploy
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/stellar_expense_splitting.wasm \
  --source deployer \
  --network testnet
```

### Contract Çağırma

```bash
# Initialize
soroban contract invoke \
  --id CONTRACT_ID \
  --source deployer \
  --network testnet \
  -- initialize

# Grup oluştur
soroban contract invoke \
  --id CONTRACT_ID \
  --source deployer \
  --network testnet \
  -- create_group \
  --group_id "trip-2024" \
  --admin deployer
```

---

## 📁 Proje Yapısı

```
stellar-yobö/
├── frontend/                   # Next.js frontend uygulaması
│   ├── app/                    # App router sayfaları
│   │   ├── page.tsx           # Landing page
│   │   └── app/
│   │       └── page.tsx       # Ana uygulama
│   ├── components/             # React bileşenleri
│   │   ├── app/               # Uygulama bileşenleri
│   │   │   ├── wallet-connect-modal.tsx
│   │   │   ├── settle-payment-modal.tsx
│   │   │   ├── members-card.tsx
│   │   │   ├── add-expense-card.tsx
│   │   │   └── settlement-card.tsx
│   │   └── ui/                # Shadcn UI bileşenleri
│   ├── lib/                   # Utility fonksiyonları
│   │   ├── stellar.ts         # Stellar SDK entegrasyonu
│   │   ├── hooks/
│   │   │   └── useStellarWallet.ts
│   │   └── types.ts           # TypeScript tipleri
│   └── package.json
│
├── stellar-contract/           # Soroban smart contract
│   ├── src/
│   │   ├── lib.rs             # Ana contract
│   │   ├── expense_contract.rs # Expense logic
│   │   └── tests.rs           # Unit testler
│   ├── Cargo.toml
│   └── .cargo/
│       └── config.toml        # WASM build config
│
└── README.md                   # Bu dosya
```

---

## 🔌 API Referansı

### Stellar Service

```typescript
import { stellarService } from '@/lib/stellar'

// Cüzdan bağla
const wallet = await stellarService.connectWallet()
// Returns: { isConnected: boolean, publicKey: string }

// Bakiye sorgula
const balance = await stellarService.getAccountBalance(publicKey)
// Returns: "100.0000000"

// Ödeme gönder
const result = await stellarService.signAndSubmitPayment(
  sourcePublicKey,
  {
    destinationId: "GXXX...",
    amount: "10.5",
    memo: "Settlement payment"
  }
)
// Returns: Transaction result

// Adres doğrula
const isValid = stellarService.isValidStellarAddress("GXXX...")
// Returns: boolean
```

### React Hook

```typescript
import { useStellarWallet } from '@/lib/hooks/useStellarWallet'

function Component() {
  const {
    walletInfo,      // { isConnected, publicKey }
    balance,         // "100.00"
    isLoading,       // boolean
    error,           // string | null
    connectWallet,   // () => Promise<void>
    disconnectWallet,// () => void
    sendPayment,     // (params) => Promise<Result>
    refreshBalance,  // () => Promise<void>
  } = useStellarWallet()
}
```

---

## 🧪 Test

### Frontend Tests

```bash
cd frontend
npm run test
npm run test:e2e
```

### Smart Contract Tests

```bash
cd stellar-contract
cargo test

# Belirli test
cargo test test_add_expense

# Verbose output
cargo test -- --nocapture
```

---

## 🔒 Güvenlik Notları

⚠️ **Önemli:**

1. Bu uygulama varsayılan olarak **Stellar Testnet** kullanır
2. **Seed phrase veya private key'inizi asla paylaşmayın**
3. Transaction'ları imzalamadan önce detayları doğrulayın
4. Mainnet'e geçmeden önce kapsamlı test yapın

### Mainnet'e Geçiş

```typescript
// lib/stellar.ts içinde değiştirin:
const server = new StellarSdk.Horizon.Server('https://horizon.stellar.org')
// networkPassphrase: StellarSdk.Networks.PUBLIC
```

---

## 🤝 Katkıda Bulunma

Katkılarınızı bekliyoruz! 

1. Fork'layın
2. Feature branch oluşturun (`git checkout -b feature/amazing-feature`)
3. Değişikliklerinizi commit'leyin (`git commit -m 'Add amazing feature'`)
4. Branch'i push'layın (`git push origin feature/amazing-feature`)
5. Pull Request açın

### Geliştirme Kuralları

- TypeScript strict mode kullanın
- Tüm yeni özellikler için test yazın
- Commit mesajları [Conventional Commits](https://www.conventionalcommits.org/) formatında olmalı
- PR açmadan önce `npm run lint` çalıştırın

---

## 📄 Lisans

Bu proje MIT lisansı altında lisanslanmıştır. Detaylar için [LICENSE](LICENSE) dosyasına bakın.

---

## 🙏 Teşekkürler

- [Stellar Development Foundation](https://stellar.org/)
- [Soroban](https://soroban.stellar.org/)
- [Freighter Wallet](https://freighter.app/)
- [Shadcn/ui](https://ui.shadcn.com/)

---

## 📞 İletişim

- **GitHub Issues:** Bug raporları ve özellik istekleri için
- **Twitter:** [@stellarpaysplit](https://twitter.com/stellarpaysplit)
- **Email:** contact@stellarpaysplit.com

---

<p align="center">
  Built with ❤️ for the Stellar ecosystem
</p>

<p align="center">
  <a href="https://stellar.org">
    <img src="https://stellar.org/favicon.ico" alt="Stellar" width="32" height="32">
  </a>
</p>
