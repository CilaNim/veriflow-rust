# VeriFlow (100% Rust Full-Stack, v2 Dual-Role)

Двухролевая антифрод-платформа в реальном времени, целиком написанная на Rust (Cargo workspace: `backend` + `frontend`).

VeriFlow объединяет два сценария в одном приложении:
- **Buyer Mode (`buyer_engine`)**: проверка продавцов, интернет-магазинов и аккаунтов в соцсетях перед оплатой (`Trust Score 0–100`, база жалоб сообщества, гайд по категориям и статьи по безопасности).
- **Seller Mode (`merchant_engine`)**: скоринг платёжных транзакций на чекауте, расчёт 10-минутного `velocity_10m`, ручной разбор вердиктов и настройка правил.
- **IP Guard**: защита учётной записи по списку доверенных IP с блокировкой входа и 6-значным кодом подтверждения при смене сети.

## Ссылки

- **GitHub Repository:** https://github.com/CilaNim/veriflow-rust
- **GitHub Pages (Store Verification Portal & Guide):** https://cilanim.github.io/veriflow-rust/

---

## Архитектура

Проект организован как единый Cargo Workspace (`resolver = "2"`):

```text
veriflow-rust/
├── Cargo.toml                  # Workspace: backend + frontend
├── firebase.json               # Конфигурация Firestore (rules + indexes)
├── firestore.rules             # Правила доступа к users, settings, transactions, buyer_checks, ip_challenges, activity_logs
├── firestore.indexes.json      # Композитные индексы для transactions, buyer_checks, ip_challenges, activity_logs
├── .github/workflows/
│   ├── ci.yml                  # GitHub Actions (workspace check, backend tests, WASM check)
│   └── pages.yml               # Деплой статического портала docs/ на GitHub Pages
├── docs/                       # Двуязычный портал проверки магазинов и симулятор (GitHub Pages)
├── backend/                    # REST API (Axum 0.7 + Tokio) и два ML/Rule движка
│   └── src/
│       ├── ml/                 # Feature engineering, датасеты (seed 42 и 101), FraudModel и BuyerFraudModel
│       ├── engine/             # seller_rules, buyer_rules и единый scorer
│       ├── firebase/           # REST-клиенты Firebase Auth и Cloud Firestore v1
│       ├── services/           # Извлечение IP, маскирование email, генерация challenge-кодов
│       └── handlers/           # /api/v1/{auth,buyer,seller,transactions,metrics,settings,activity,network}
└── frontend/                   # SPA/PWA на Leptos 0.6 (CSR, WASM через Trunk)
    ├── manifest.json           # PWA-манифест (тёплый бордово-кремовый профиль #6B242B / #FAF8F7)
    └── src/
        ├── api.rs              # Типизированный клиент к /api/v1
        ├── app.rs              # RoleGateway (sessionStorage), IP-challenge состояние, контекст и роутинг
        ├── i18n.rs             # Двуязычный словарь RU / EN
        └── components/         # role_gateway, auth_view, ip_verify_view, navbar, buyer/*, seller/*, shared/*
```

### Основные модули v2

1. **RoleGateway (выбор роли на каждом визите)**:
   - Состояние текущей роли хранится только в `SessionStorage` (`veriflow_visit_role`), поэтому при открытии новой вкладки или новом визите пользователь всегда попадает на экран выбора роли (**Покупатель** или **Продавец / Бизнес**).
   - После входа роль можно переключить из шапки интерфейса (`PATCH /api/v1/auth/role` + обновление контекста).
2. **Buyer Mode (`buyer_engine`)**:
   - Нормализует URL, домен или ник продавца (`normalize_seller_target`), проверяет punycode (`xn--`), IP-хосты, рискованные TLD и тайпосквоттинг.
   - Учитывает 8 признаков (`BuyerFeatures`): процент скидки относительно рыночной цены, возраст аккаунта, число и рейтинг отзывов, требование полной предоплаты, отказ от самовывоза, жалобы сообщества `REPORT_SCAM` из Firestore (`buyer_checks`) и подозрительные сигналы.
   - `BuyerFraudModel` (24 Decision Stumps + Logistic Regression, `seed = 101`, `buyer_model_weights.json`) в паре с 7 правилами `buyer_rules.rs` рассчитывает `Trust Score (0–100)` и вердикт `SAFE` / `CAUTION` / `SCAM`.
   - Интерфейс содержит 3-вкладочный отчёт (**Обзор / Детали анализа / Рекомендации**), кнопки обратной связи сообщества, гайд по 6 категориям магазинов, 3 подробные статьи по защите от мошенничества и историю проверок с экспортом в CSV.
3. **Seller Mode (`merchant_engine`)**:
   - Оценивает платёжные операции по 8 признакам (`TransactionFeatures`) через `FraudModel` (`seed = 42`, `model_weights.json`) и 7 правил (`GEO_MISMATCH`, `VELOCITY_SPIKE`, `HIGH_AMOUNT_ANOMALY`, `NEW_ACCOUNT_HIGH_RISK`, `NEW_DEVICE_FOREIGN_IP`, `DISPOSABLE_EMAIL`, `NIGHT_HIGH_TICKET`).
   - Для каждого запроса `POST /api/v1/seller/transactions/analyze` (и совместимого алиаса `/api/v1/transactions/analyze`) вычисляет реальный `velocity_10m` по недавним документам в Firestore.
   - Поддерживает ручной пересмотр решения (Override `APPROVE`/`REVIEW`/`BLOCK` с заметкой аналитика), настройку порогов и весов правил.
4. **IP Guard (защита входа по доверенным IP)**:
   - При регистрации текущий IP пользователя сохраняется в `users/{uid}.trusted_ips`.
   - При последующем входе с нового или неизвестного IP-адреса бэкенд не выдаёт токен сразу, а возвращает статус `IP_CONFIRMATION_REQUIRED`, создаёт запись в `ip_challenges/{challenge_id}` с 6-значным кодом (TTL 10 минут) и переводит клиент на экран `IpVerifyView`.
   - После подтверждения кода (`POST /api/v1/auth/verify-ip`) новый IP добавляется в `trusted_ips`. В разделе **Безопасность IP** (`SecurityView`) пользователь может просматривать активные адреса и отзывать лишние IP (`DELETE /api/v1/auth/trusted-ips/:ip`).
5. **Дизайн-система и мобильная PWA-адаптация**:
   - Светлая бордово-кремовая палитра (`#FAF8F7` фон, `#FFFFFF` карточки с `rounded-2xl` и границей `#EAE3E1`, `#6B242B` основной акцент) без тяжёлых теней и градиентного шума.
   - Подключён `frontend/manifest.json` и адаптивная нижняя навигация на мобильных экранах (`< 768px`).

### Стек без C-зависимостей (`rustls`)

Во всём проекте исключены системные C-зависимости (в частности, OpenSSL / `native-tls`):

- `reqwest` подключается с `default-features = false` и `rustls-tls` — весь TLS для запросов к Firebase Auth, Cloud Firestore и IP-резолверу работает на чистом Rust (`rustls`).
- ML-обучение, детерминированный генератор сэмплов (Xorshift64 / SplitMix64) и инференс для обеих моделей выполняются внутри `veriflow-backend` без Python-сервисов и FFI.
- Фронтенд компилируется в `wasm32-unknown-unknown` через `trunk` без Node.js-бандлеров.

---

## Настройка Firebase Auth и Cloud Firestore (REST + `.env`)

Бэкенд работает с Firebase через официальные REST API (`identitytoolkit.googleapis.com` и `firestore.googleapis.com/v1`) от имени авторизованного пользователя по `Authorization: Bearer <idToken>`. Сервисные JSON-ключи (`*.key.json`) не требуются.

### 1. Подготовка проекта в Firebase Console

1. Создайте проект в [Firebase Console](https://console.firebase.google.com/).
2. В разделе **Authentication → Sign-in method** включите провайдер **Email/Password**.
3. В разделе **Project Settings → General** скопируйте **Project ID** и **Web API Key**.
4. В разделе **Firestore Database** создайте базу данных Cloud Firestore.
5. Разверните правила и композитные индексы из корня репозитория:

```bash
firebase deploy --only firestore
```

В `firestore.indexes.json` описаны композитные индексы для 4 коллекций:
- `transactions`: (`owner_uid` ASC, `created_at` DESC) и (`owner_uid` ASC, `user_email` ASC, `created_at` DESC)
- `buyer_checks`: (`owner_uid` ASC, `created_at` DESC) и (`normalized_seller` ASC, `user_feedback` ASC)
- `ip_challenges`: (`uid` ASC, `created_at` DESC)
- `activity_logs`: (`uid` ASC, `created_at` DESC)

### 2. Конфигурация `backend/.env`

Скопируйте `backend/.env.example` в `backend/.env` и укажите параметры проекта:

```env
SERVER_HOST=0.0.0.0
SERVER_PORT=8000
FIREBASE_PROJECT_ID=your_firebase_project_id
FIREBASE_WEB_API_KEY=your_firebase_web_api_key
CORS_ORIGINS=http://localhost:5173,http://127.0.0.1:5173
MODEL_WEIGHTS_PATH=model_weights.json
BUYER_MODEL_WEIGHTS_PATH=buyer_model_weights.json
```

---

## Локальный запуск

### Предварительные требования

- Rust (`rustup` со стабильным тулчейном)
- Таргет WebAssembly:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- Trunk:
  ```bash
  cargo install trunk
  ```

### Запуск бэкенда

Из корня репозитория:

```bash
cargo run --manifest-path backend/Cargo.toml
```

Сервер запускается на `http://0.0.0.0:8000` (API доступно на `http://127.0.0.1:8000/api/v1`), при старте загружает или обучает обе модели (`FraudModel` и `BuyerFraudModel`).

### Запуск фронтенда

Во втором терминале:

```bash
cd frontend
trunk serve
```

Веб-интерфейс откроется на `http://127.0.0.1:5173` (`frontend/Trunk.toml`).

### Проверки и тесты

```bash
cargo check --workspace
cargo test --manifest-path backend/Cargo.toml
cargo check --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown
```

---

## Сценарий питч-демо (3 минуты)

- **0:00 – 0:35 | RoleGateway и вход в Buyer Mode**
  - Открываем `http://127.0.0.1:5173` (или портал на GitHub Pages `https://cilanim.github.io/veriflow-rust/`). На экране **RoleGateway** показываем, что выбор роли запрашивается при каждом новом визите, и выбираем **«Я Покупатель»**.
  - Регистрируем аккаунт (или входим): текущий IP автоматически определяется и попадает в `trusted_ips`, а бэкенд сразу создаёт стартовые записи проверок продавцов и транзакций.
- **0:35 – 1:25 | Buyer Mode: проверка продавца, Trust Score и база жалоб**
  - На главном экране вводим подозрительный магазин (или нажимаем пресет с фейковым iPhone -70% / предоплатой на личную карту) и запускаем проверку.
  - Показываем отчёт с `Trust Score (0–100)` и тремя вкладками (**Обзор**, **Детали анализа**, **Рекомендации**). Нажимаем **«Сообщить об обмане»** (`REPORT_SCAM`) и повторно проверяем того же продавца — демонстрируем рост счётчика `community_complaints` и снижение индекса доверия.
  - Кратко показываем гайд по 6 категориям магазинов и статьи по защите от скама.
- **1:25 – 2:10 | IP Guard: защита при входе с нового IP**
  - Демонстрируем сценарий смены сети / незнакомого IP: вход блокируется статусом `IP_CONFIRMATION_REQUIRED`, открывается форма подтверждения 6-значным кодом (`ip_challenges`).
  - Вводим код подтверждения — новый IP добавляется в список доверенных. Переходим в **Безопасность IP** и показываем управление списком доверенных адресов с возможностью отзыва.
- **2:10 – 3:00 | Seller Mode: мониторинг, симулятор и технический итог**
  - Переключаем роль на **«Я Продавец / Бизнес»** через кнопку смены роли в шапке.
  - На **Dashboard** фильтруем транзакции, открываем подозрительный платёж в `TransactionDrawer` и делаем ручной Override вердикта; в **Симуляторе** запускаем серию запросов, чтобы показать live-срабатывание `VELOCITY_SPIKE` по Firestore.
  - Финал: вся платформа — от WASM-интерфейса и PWA до Axum API и двух ML-моделей — работает на одном языке Rust без C-зависимостей (`rustls`).

---

## Команда

- Жанара (@batinmaster) — Project Manager
- Сальма (@salma_nazar) — Designer (UI/UX)
- Бегимай (@loatheoncyrillic) — Pitcher
- Бибол (@CiLaNiM) — Frontend-разработка
- Суля (@k_d_r_v) — Backend-разработка
