# VeriFlow (100% Rust Full-Stack, v4 Dual-Role)

Двухролевая антифрод-платформа в реальном времени, целиком написанная на Rust (Cargo workspace: `backend` + `frontend`).

VeriFlow объединяет два самостоятельных интерфейса, инспекцию реальных URL и два скоринг-движка под единым брендом **VeriFlow**:
- **Режим покупателя (`buyer_engine` + `url_inspector`)**: проверка интернет-магазинов, маркетплейсов и продавцов в соцсетях по реальному URL (`Trust Score 0–100`, живой разбор HTML/OpenGraph/JSON-LD, RDAP-возраст домена и DNS-страна сервера, двусторонние риски для покупателя и продавца, жалобы сообщества, гайд по 6 категориям и советы по безопасности).
- **Режим продавца (`merchant_engine`)**: 4-экранная панель мерчанта для контроля заказов в KGS (`сом`), анализа дневной активности, ручного разбора подозрительных платежей с отображением рисков обеих сторон, настройки правил защиты и webhook-интеграций.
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
├── docs/                       # Двуязычный портал VeriFlow на GitHub Pages (RDAP/DoH live-инспекция + Seller-симулятор)
├── backend/                    # REST API (Axum 0.7 + Tokio) и два ML/Rule движка
│   └── src/
│       ├── ml/                 # Feature engineering, датасеты (seed 42 и 101), FraudModel и BuyerFraudModel
│       ├── engine/             # seller_rules, buyer_rules, scorer и dual_scorer (buyer_risks + seller_risks)
│       ├── firebase/           # REST-клиенты Firebase Auth и Cloud Firestore v1
│       ├── services/           # url_inspector (HTTP GET + scraper + DNS + RDAP), ip_service
│       └── handlers/           # /api/v1/{auth,buyer,seller,transactions,metrics,settings,activity,network}
└── frontend/                   # SPA/PWA на Leptos 0.6 (CSR, WASM через Trunk)
    ├── manifest.json           # PWA-манифест VeriFlow (палитра #6B242B / #FAF8F7)
    └── src/
        ├── api.rs              # Типизированный клиент к /api/v1
        ├── app.rs              # RoleGateway (sessionStorage), IP-challenge состояние, контекст и роутинг
        ├── i18n.rs             # Двуязычный словарь RU / EN
        └── components/         # role_gateway, auth_view, ip_verify_view, buyer/*, seller/*, shared/*
```

### Основные модули v4

1. **RoleGateway (выбор роли на каждом визите)**:
   - Текущая роль хранится только в `SessionStorage` (`veriflow_visit_role`), поэтому при открытии новой вкладки или новом визите пользователь всегда начинает с выбора роли (**Покупатель** или **Продавец / Бизнес**).
   - После входа роль можно переключить из шапки интерфейса (`PATCH /api/v1/auth/role`).
2. **Реальная инспекция URL (`backend/src/services/url_inspector.rs`)**:
   - Нормализует ввод (`@handle`, голый домен или полный URL) и классифицирует площадку (`instagram`, `telegram`, `wildberries`, `ozon`, `aliexpress`, `lalafo`, `website`).
   - Выполняет HTTP `GET` через `reqwest` (`rustls`, таймаут 6 с) с определением `fetch_status` (`OK`, `RESTRICTED_BY_SITE`, `UNREACHABLE`) и количества редиректов.
   - Парсит HTML-документ через pure-Rust крейт `scraper`: извлекает `<title>`, OpenGraph (`og:title`, `og:description`, `og:image`), JSON-LD (`Product`, `Offer`, `AggregateRating`), найденные цены/валюты, рейтинги, маркеры предоплаты/защиты покупателя, телефоны, email и юридические реквизиты (`ИНН`, `ОГРН`, `ОсОО`, `ИП`).
   - Параллельно через `tokio::join!` определяет IP и страну сервера (`tokio::net::lookup_host`) и запрашивает возраст домена и регистратора через RDAP (`https://rdap.org/domain/{registrable_domain}`).
   - В автономном режиме GitHub Pages (`docs/app.js`) браузер также выполняет live-запросы к `rdap.org` и Google DNS-over-HTTPS (`dns.google/resolve`), а при подключении локального бэкенда делегирует разбор на `POST /api/v1/buyer/checks/analyze`.
3. **Двусторонний скоринг в режиме покупателя (`backend/src/engine/dual_scorer.rs`)**:
   - `score_dual_url_check` формирует признаки `BuyerFeatures` прежде всего из реальных фактов `InspectedSiteData` (возраст домена из RDAP, найденная цена, HTTPS, доступность сайта, сигналы предоплаты, отсутствие контактов) и применяет ручные параметры сделки только при их явном заполнении.
   - `BuyerFraudModel` (24 Decision Stumps + Logistic Regression, `seed = 101`) и правила `buyer_rules.rs` рассчитывают `Trust Score (0–100)` и вердикт `SAFE` / `CAUTION` / `SCAM`, возвращая раздельно:
     - **Риски для покупателя (`buyer_risks`, `buyer_risk_score`)**: риск потери предоплаты, молодой домен, отсутствие HTTPS или контактов, ценовая аномалия, жалобы сообщества `REPORT_SCAM` в Firestore (`buyer_checks`).
     - **Риски для продавца / площадки (`seller_risks`, `seller_risk_score`)**: риск кардинга и чарджбэков, отсутствие 3-D Secure / верификации, риск возвратного фрода, трансграничное расхождение ГЕО сервера и рынка.
   - В интерфейсе отображаются карточка извлечённых фактов сайта (`extracted_summary`), две колонки рисков (для покупателя и для продавца), 3-вкладочный отчёт, история проверок с CSV-экспортом, гайд по 6 категориям магазинов и 3 статьи по безопасности.
4. **Режим продавца — VeriFlow Seller (`merchant_engine`)**:
   - Боковое меню из 7 разделов (**Обзор**, **Транзакции**, **Проверка вручную**, **Правила защиты**, **Аналитика**, **Интеграции**, **Настройки**) и верхняя панель с селектором магазина и переключателем языка `[ RU | EN ]`.
   - **Обзор безопасности**: 4 KPI-карточки, дневной график «Активность проверок» (`daily_activity`), круговая диаграмма «Решения по заказам» и список последних подозрительных заказов в сомах (`#10482`, `#10470`, `#10463` — `сом`, г. Бишкек).
   - **Транзакции и симулятор**: фильтры по статусам/периоду/сумме/риску, поиск, пагинация и модал «+ Тестовый заказ» для live-скоринга через `FraudModel` (`seed = 42`) и 7 правил с расчётом `velocity_10m` по Firestore.
   - **Проверка вручную**: детальная карточка заказа с раздельным отображением рисков продавца и рисков покупателя/контрагента и кнопками ручного решения (`Разрешить` / `Отклонить` / `Оставить на проверке`).
   - **Правила защиты и Интеграции**: тумблеры автопроверки и автоблокировки высокого риска, порог блокировки (`>= 80%`), веса 7 правил, подключение платёжного провайдера и `Webhook / API`.
5. **IP Guard (защита входа по доверенным IP)**:
   - При регистрации текущий IP пользователя сохраняется в `users/{uid}.trusted_ips`.
   - При входе с незнакомого IP бэкенд возвращает `IP_CONFIRMATION_REQUIRED`, создаёт challenge в `ip_challenges/{challenge_id}` с 6-значным кодом (TTL 10 минут) и переводит клиент на экран `IpVerifyView`.
   - После ввода кода (`POST /api/v1/auth/verify-ip`) адрес добавляется в `trusted_ips`. В разделе **Безопасность IP** (`SecurityView`) можно просматривать доверенные адреса и отзывать лишние (`DELETE /api/v1/auth/trusted-ips/:ip`).
6. **Дизайн-система и мобильная PWA-адаптация**:
   - Единая светлая бордово-кремовая палитра (`#FAF8F7` фон, `#FFFFFF` карточки с `rounded-2xl` и границей `#EAE3E1`, `#6B242B` основной акцент).
   - Подключён `frontend/manifest.json` и адаптивная навигация для мобильных экранов.

### Стек без C-зависимостей (`rustls`)

Во всём проекте исключены системные C-зависимости (в частности, OpenSSL / `native-tls`):

- `reqwest` подключается с `default-features = false` и `rustls-tls` — весь TLS для запросов к Firebase Auth, Cloud Firestore, проверяемым сайтам, RDAP и IP-резолверу работает на чистом Rust (`rustls`).
- Парсинг HTML (`scraper` + `url`), ML-обучение, детерминированный генератор сэмплов (Xorshift64 / SplitMix64) и инференс для обеих моделей выполняются внутри `veriflow-backend` без Python-сервисов и FFI.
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

## Мобильная версия и установка PWA на Android / iOS

И веб-приложение на Leptos WASM (`frontend/`), и статический портал на GitHub Pages (`docs/`) адаптированы под мобильные экраны `360px–430px` с поддержкой безопасных отступов (`viewport-fit=cover`, `env(safe-area-inset-top)`, `env(safe-area-inset-bottom)`), фиксированной нижней 4-вкладочной навигацией, выдвижными Bottom Sheet меню и мобильными карточками заказов без горизонтального скролла.

- **Android (Chrome / Edge — установка и Web Share Target):**
  1. Откройте `https://cilanim.github.io/veriflow-rust/` (или локальный стенд) в Chrome на Android.
  2. Нажмите меню браузера (`⋮`) → **«Установить приложение»** / **«Добавить на главный экран»** (используются `manifest.json` и `icon.svg`, режим `standalone`).
  3. Благодаря настройке `share_target` в `manifest.json`, после установки VeriFlow появляется в системном меню **«Поделиться»** в Instagram, Telegram и браузере: переданная ссылка или `@профиль` из параметров `?url=` / `?text=` автоматически подставляется в поле проверки и запускает анализ в режиме покупателя.

- **iOS (Safari — Add to Home Screen и адаптация ввода):**
  1. Откройте VeriFlow в Safari на iPhone и нажмите кнопку **«Поделиться»** → **«На экран „Домой“»**.
  2. Приложение запускается в полноэкранном режиме (`apple-mobile-web-app-capable`) с корректным отступом под Dynamic Island и нижний индикатор.
  3. Для всех полей ввода заданы размер шрифта `16px` (`text-base` на мобильных экранах — без автозума Safari), профильные клавиатуры (`inputmode="url"`, `email`, `decimal`, `numeric`) и `autocomplete="one-time-code"` для 6-значного кода IP Guard.

---

## Сценарий питч-демо (3 минуты)

- **0:00 – 0:45 | RoleGateway и живая URL-инспекция в VeriFlow (Buyer Mode)**
  - Открываем `http://127.0.0.1:5173` (или портал на GitHub Pages `https://cilanim.github.io/veriflow-rust/`). На экране **RoleGateway** показываем выбор роли на каждом новом визите и входим как **Покупатель**.
  - Вводим два разных реальных домена подряд: бэкенд в реальном времени тянет HTML/OG/JSON-LD (`scraper`), возраст домена (`rdap.org`) и страну сервера (DNS), выдавая уникальные оценки `Trust Score`, карточку извлечённых фактов и две колонки рисков — для покупателя и для продавца.
  - Отмечаем подозрительного продавца кнопкой **«Сообщить об обмане»** (`REPORT_SCAM`) и при повторной проверке показываем рост `community_complaints`.
- **0:45 – 1:25 | IP Guard: защита входа с нового IP**
  - Показываем сценарий входа с незнакомого IP-адреса: сервер возвращает `IP_CONFIRMATION_REQUIRED`, фиксирует вызов в `ip_challenges` и запрашивает 6-значный код подтверждения.
  - После подтверждения кода адрес добавляется в `trusted_ips`.
- **1:25 – 2:30 | VeriFlow Seller: заказы в сомах, ручная проверка и velocity**
  - Переключаем роль на **Продавец / Бизнес** в шапке.
  - На экране **Обзор безопасности** показываем 4 KPI-карточки, дневную активность, диаграмму решений и подозрительные заказы в Бишкеке (`#10482` на `12 900 сом`, `#10470` на `7 490 сом`, `#10463` на `18 200 сом`).
  - Переходим в **Проверка вручную** по заказу `#10482`: показываем индикаторы риска для продавца и контрагента, блок «Почему заказ отмечен» и ручное решение (`Разрешить` / `Отклонить` / `Оставить на проверке`).
  - В разделе **Транзакции** открываем **«+ Тестовый заказ»** и отправляем серию запросов, демонстрируя расчёт `velocity_10m` по Firestore.
- **2:30 – 3:00 | Правила, Интеграции и технический итог**
  - В **Правилах защиты** и **Интеграциях** показываем тумблеры автоблокировки, порог `>= 80%`, настройки `Webhook / API` и управление доверенными IP в **Настройках**.
  - Финал: вся платформа VeriFlow — от WASM/PWA интерфейса до Axum API, HTML/RDAP/DNS-инспектора и двух ML-движков — написана на Rust без единой C-зависимости (`rustls`).

---

## Команда

- Жанара (@batinmaster) — Project Manager
- Сальма (@salma_nazar) — Designer (UI/UX)
- Бегимай (@loatheoncyrillic) — Pitcher
- Бибол (@CiLaNiM) — Frontend-разработка
- Суля (@k_d_r_v) — Backend-разработка
