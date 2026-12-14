# VeriFlow (100% Rust Full-Stack, v3 Dual-Role)

Двухролевая антифрод-платформа в реальном времени, целиком написанная на Rust (Cargo workspace: `backend` + `frontend`).

VeriFlow объединяет два самостоятельных интерфейса и два скоринг-движка в одном приложении:
- **AntiFraud — Buyer Mode (`buyer_engine`)**: потребительский сервис проверки интернет-магазинов и продавцов в соцсетях перед оплатой (`Trust Score 0–100`, пример проверки `shop.bags.kg`, жалобы сообщества, гайд по 6 категориям и советы по безопасности).
- **AI Anti-Fraud — Seller Mode (`merchant_engine`)**: 4-экранная панель мерчанта для контроля заказов в KGS (`сом`), анализа дневной активности, ручного разбора подозрительных платежей, настройки правил защиты и webhook-интеграций.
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
├── docs/                       # Двуязычный портал проверки магазинов и Seller-симулятор (GitHub Pages)
├── backend/                    # REST API (Axum 0.7 + Tokio) и два ML/Rule движка
│   └── src/
│       ├── ml/                 # Feature engineering, датасеты (seed 42 и 101), FraudModel и BuyerFraudModel
│       ├── engine/             # seller_rules, buyer_rules и единый scorer
│       ├── firebase/           # REST-клиенты Firebase Auth и Cloud Firestore v1
│       ├── services/           # Извлечение IP, маскирование email, генерация challenge-кодов
│       └── handlers/           # /api/v1/{auth,buyer,seller,transactions,metrics,settings,activity,network}
└── frontend/                   # SPA/PWA на Leptos 0.6 (CSR, WASM через Trunk)
    ├── manifest.json           # PWA-манифест (бордово-кремовая палитра #6B242B / #FAF8F7)
    └── src/
        ├── api.rs              # Типизированный клиент к /api/v1
        ├── app.rs              # RoleGateway (sessionStorage), IP-challenge состояние, контекст и роутинг
        ├── i18n.rs             # Двуязычный словарь RU / EN
        └── components/         # role_gateway, auth_view, ip_verify_view, buyer/*, seller/*, shared/*
```

### Основные модули v3

1. **RoleGateway (выбор роли на каждом визите)**:
   - Текущая роль хранится только в `SessionStorage` (`veriflow_visit_role`), поэтому при открытии новой вкладки или новом визите пользователь всегда начинает с выбора роли (**Покупатель** или **Продавец / Бизнес**).
   - После входа роль можно переключить из шапки интерфейса (`PATCH /api/v1/auth/role`).
2. **Buyer Mode — `AntiFraud` (`buyer_engine`)**:
   - **Главная («Проверь магазин перед покупкой»)**: строка поиска продавца с поддержкой площадок (`Instagram`, `Telegram`, `WB`, `OZON`, `AliExpress`), раскрываемые параметры сделки и быстрые пресеты, 3-шаговый блок «Как это работает?», 4 преимущества, карточка примера отчёта (`shop.bags.kg`, `82 / 100`, `Низкий риск`), блок «Советы для безопасных покупок» и баннер «Больше возможностей с Pro».
   - **Скоринг продавца**: нормализует URL/ник (`normalize_seller_target`), проверяет punycode (`xn--`), IP-хосты, рискованные TLD и тайпосквоттинг. `BuyerFraudModel` (24 Decision Stumps + Logistic Regression, `seed = 101`) и 7 правил `buyer_rules.rs` оценивают 8 признаков (`BuyerFeatures`), включая скидку относительно рыночной цены, предоплату, отказ от самовывоза и жалобы сообщества `REPORT_SCAM` из Firestore (`buyer_checks`).
   - **Отчёт и база знаний**: 3-вкладочный отчёт (`Trust Score 0–100`, `SAFE` / `CAUTION` / `SCAM`, кнопки обратной связи сообщества), история проверок с экспортом в CSV, гайд по 6 категориям магазинов и 3 подробные статьи.
3. **Seller Mode — `AI Anti-Fraud` (`merchant_engine`)**:
   - Боковое меню из 7 разделов (**Обзор**, **Транзакции**, **Проверка вручную**, **Правила защиты**, **Аналитика**, **Интеграции**, **Настройки**) и верхняя панель с селектором магазина, индикатором демо-данных и переключателем языка `[ RU | EN ]`.
   - **Обзор безопасности**: 4 KPI-карточки (проверено заказов, на проверке, заблокировано, нужна проверка), график «Активность проверок» по дням (`daily_activity`), круговая диаграмма «Решения по заказам» и список последних подозрительных заказов в сомах (`#10482`, `#10470`, `#10463` — `сом`, г. Бишкек).
   - **Транзакции и симулятор**: фильтрация по статусам, периоду, сумме и уровню риска, поиск, пагинация и модал «+ Тестовый заказ» для live-скоринга через `FraudModel` (`seed = 42`) и 7 правил с расчётом 10-минутного `velocity_10m` по Firestore.
   - **Проверка вручную**: детальная карточка заказа (информация о заказе, число позиций, способ оплаты, город доставки, неудачные попытки оплаты, индикаторы риска, блок «Почему заказ отмечен») и кнопки ручного решения (`Разрешить` / `Отклонить` / `Оставить на проверке`).
   - **Правила защиты и Интеграции**: тумблеры автопроверки заказов и автоблокировки высокого риска, порог блокировки (например, `>= 80%`), веса 7 правил, подключение платёжного провайдера и настройка `Webhook / API`.
4. **IP Guard (защита входа по доверенным IP)**:
   - При регистрации текущий IP пользователя записывается в `users/{uid}.trusted_ips`.
   - При входе с незнакомого IP бэкенд возвращает `IP_CONFIRMATION_REQUIRED`, создаёт challenge в `ip_challenges/{challenge_id}` с 6-значным кодом (TTL 10 минут) и открывает экран `IpVerifyView`.
   - После ввода кода (`POST /api/v1/auth/verify-ip`) адрес добавляется в `trusted_ips`. В разделе **Настройки / Безопасность IP** (`SecurityView`) можно просматривать доверенные адреса и отзывать лишние (`DELETE /api/v1/auth/trusted-ips/:ip`).
5. **Дизайн-система и мобильная PWA-адаптация**:
   - Светлая бордово-кремовая палитра (`#FAF8F7` фон, `#FFFFFF` карточки с `rounded-2xl` и границей `#EAE3E1`, `#6B242B` основной акцент).
   - Подключён `frontend/manifest.json` и адаптивная навигация для мобильных экранов.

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

- **0:00 – 0:40 | RoleGateway и `AntiFraud` (Buyer Mode)**
  - Открываем `http://127.0.0.1:5173` (или портал на GitHub Pages `https://cilanim.github.io/veriflow-rust/`). На экране **RoleGateway** показываем, что выбор роли происходит при каждом новом визите, и входим как **Покупатель**.
  - Показываем главный экран: строку поиска магазина, поддерживаемые площадки (`Instagram`, `Telegram`, `WB`, `OZON`, `AliExpress`), карточку примера проверки `shop.bags.kg` (`82 / 100`, `Низкий риск`) и 3-шаговую схему «Как это работает?».
  - Запускаем проверку подозрительного продавца с большой скидкой и предоплатой на карту, отмечаем жалобу сообщества (`REPORT_SCAM`) и показываем падение `Trust Score` при повторной проверке.
- **0:40 – 1:25 | IP Guard: защита входа с нового IP**
  - Показываем сценарий входа с незнакомого IP-адреса: сервер возвращает `IP_CONFIRMATION_REQUIRED`, фиксирует вызов в `ip_challenges` и запрашивает 6-значный код подтверждения.
  - После подтверждения кода адрес добавляется в `trusted_ips`.
- **1:25 – 2:30 | `AI Anti-Fraud` (Seller Mode): обзор, заказы в сомах и ручная проверка**
  - Переключаем роль на **Продавец / Бизнес** в шапке.
  - На экране **Обзор безопасности** показываем 4 KPI-карточки, дневную активность, диаграмму решений и подозрительные заказы в Бишкеке (`#10482` на `12 900 сом`, `#10470` на `7 490 сом`, `#10463` на `18 200 сом`).
  - Переходим в **Проверка вручную** по заказу `#10482`: показываем индикаторы риска (несовпадение страны карты и IP, новое устройство, неудачные попытки оплаты), блок «Почему заказ отмечен» и ручное решение (`Разрешить` / `Отклонить` / `Оставить на проверке`).
  - В разделе **Транзакции** открываем **«+ Тестовый заказ»** и отправляем серию запросов, демонстрируя расчёт `velocity_10m` по Firestore.
- **2:30 – 3:00 | Правила, Интеграции и технический итог**
  - В **Правилах защиты** и **Интеграциях** показываем тумблеры автоблокировки, порог `>= 80%`, настройки `Webhook / API` и список доверенных IP в **Настройках**.
  - Финал: вся платформа — от WASM/PWA интерфейса до Axum API и двух ML-движков — написана на Rust без единой C-зависимости (`rustls`).

---

## Команда

- Жанара (@batinmaster) — Project Manager
- Сальма (@salma_nazar) — Designer (UI/UX)
- Бегимай (@loatheoncyrillic) — Pitcher
- Бибол (@CiLaNiM) — Frontend-разработка
- Суля (@k_d_r_v) — Backend-разработка
