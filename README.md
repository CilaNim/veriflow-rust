# VeriFlow (100% Rust Full-Stack)

Система антифрод-мониторинга и скоринга транзакций в реальном времени, целиком написанная на Rust (Cargo workspace: `backend` + `frontend`).

VeriFlow оценивает платёжные операции на основе гибридного движка — сочетания ML-модели на чистом Rust и конфигурируемого набора правил — и предоставляет оператору веб-консоль на WebAssembly для разбора инцидентов, симуляции сценариев и аудита сессий.

## Ссылки

- **GitHub Repository:** https://github.com/CilaNim/veriflow-rust
- **GitHub Pages (Store Verification Portal & Guide):** https://cilanim.github.io/veriflow-rust/

---

## Архитектура

Проект организован как единый Cargo Workspace (`resolver = "2"`):

```text
veriflow-rust/
├── Cargo.toml                 # Workspace: backend + frontend
├── firebase.json              # Конфигурация Firestore (rules + indexes)
├── firestore.rules            # Правила доступа к документам по owner_uid / uid
├── firestore.indexes.json     # Композитные индексы для transactions и activity_logs
├── .github/workflows/ci.yml   # GitHub Actions (workspace check, backend tests, WASM check)
├── backend/                   # REST API (Axum 0.7 + Tokio) и скоринг-движок
│   └── src/
│       ├── ml/                # Feature engineering, детерминированный датасет, модель
│       ├── engine/            # 7 антифрод-правил и итоговый скорер
│       ├── firebase/          # REST-клиенты Firebase Auth и Cloud Firestore v1
│       ├── services/          # Извлечение и геолокация клиентского IP
│       └── handlers/          # HTTP-обработчики /api/v1/*
└── frontend/                  # SPA на Leptos 0.6 (CSR, компиляция в WASM через Trunk)
    └── src/
        ├── api.rs             # Типизированный клиент к /api/v1
        ├── app.rs             # Состояние сессии, роутинг модулей, контекст
        ├── i18n.rs            # Двуязычный словарь RU / EN
        └── components/        # Auth, ConsentModal, Dashboard, Drawer, Simulator, Activity, Settings
```

### Скоринг транзакций

1. **Feature Engineering (`backend/src/ml/features.rs`)**: из транзакции извлекаются 8 признаков (`amount_usd`, `geo_mismatch`, `is_new_device`, `account_age_days`, ночной час `00:00–05:59`, высокорисковая категория мерчанта, `velocity_10m` за последние 10 минут, одноразовый email-домен).
2. **ML-модель (`backend/src/ml/model.rs`)**: ансамбль из 24 взвешенных Decision Stumps и стандартизированной Logistic Regression, обучаемый на 3000 детерминированных сэмплах (`seed = 42`, split 80/20) с расчётом ROC-AUC на тестовой выборке и кэшированием весов в `model_weights.json`.
3. **Rule Engine (`backend/src/engine/rules.rs`)**: 7 правил с настраиваемыми флагами и весами (`GEO_MISMATCH`, `VELOCITY_SPIKE`, `HIGH_AMOUNT_ANOMALY`, `NEW_ACCOUNT_HIGH_RISK`, `NEW_DEVICE_FOREIGN_IP`, `DISPOSABLE_EMAIL`, `NIGHT_HIGH_TICKET`).
4. **Итоговый скорер (`backend/src/engine/scorer.rs`)**: взвешенная комбинация `ml_score` и `rule_score` с механизмом critical override (при `rule_score >= 75.0` или `ml_score >= 88.0` итоговый риск поднимается не ниже порога `BLOCK`), замером латентности в миллисекундах и двуязычным списком причин (`RU`/`EN`).

### Стек без C-зависимостей (`rustls`)

Во всём проекте исключены системные C-зависимости (в частности, OpenSSL / `native-tls`):

- `reqwest` подключается с `default-features = false` и флагом `rustls-tls` — весь TLS для запросов к Firebase Auth, Cloud Firestore и внешнему IP-резолверу работает на чистом Rust (`rustls`).
- ML-обучение, генератор сэмплов (Xorshift64 / SplitMix64) и инференс выполняются внутри бинарного файла `veriflow-backend` без Python-воркеров, ONNX Runtime или FFI-биндеров.
- Фронтенд собирается в `wasm32-unknown-unknown` без Node.js/npm-бандлеров: шаблоны описаны в Rust-коде через `leptos::view!`, сборку и dev-сервер обеспечивает `trunk`.

---

## Настройка Firebase Auth и Cloud Firestore (REST + `.env`)

Бэкенд работает с Firebase напрямую через официальные REST API (`identitytoolkit.googleapis.com` и `firestore.googleapis.com/v1`) от имени авторизованного пользователя по `Authorization: Bearer <idToken>`. Сервисные JSON-ключи (`*.key.json`) для работы сервера не требуются.

### 1. Подготовка проекта в Firebase Console

1. Создайте проект в [Firebase Console](https://console.firebase.google.com/).
2. В разделе **Authentication → Sign-in method** включите провайдер **Email/Password**.
3. В разделе **Project Settings → General** скопируйте **Project ID** и **Web API Key**.
4. В разделе **Firestore Database** создайте базу данных Cloud Firestore.
5. Разверните правила и композитные индексы из корня репозитория (при установленном Firebase CLI):

```bash
firebase deploy --only firestore
```

В `firestore.indexes.json` описаны три композитных индекса:
- `transactions`: `owner_uid` (ASC) + `created_at` (DESC)
- `transactions`: `owner_uid` (ASC) + `user_email` (ASC) + `created_at` (DESC)
- `activity_logs`: `uid` (ASC) + `created_at` (DESC)

### 2. Конфигурация `backend/.env`

Скопируйте шаблон `backend/.env.example` в `backend/.env` и подставьте значения своего проекта:

```env
SERVER_HOST=0.0.0.0
SERVER_PORT=8000
FIREBASE_PROJECT_ID=your_firebase_project_id
FIREBASE_WEB_API_KEY=your_firebase_web_api_key
CORS_ORIGINS=http://localhost:5173,http://127.0.0.1:5173
MODEL_WEIGHTS_PATH=model_weights.json
```

---

## Локальный запуск

### Предварительные требования

- Rust (`rustup` со стабильным тулчейном)
- Таргет WebAssembly:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- Trunk для сборки и запуска фронтенда:
  ```bash
  cargo install trunk
  ```

### Запуск бэкенда

Из корня репозитория:

```bash
cargo run --manifest-path backend/Cargo.toml
```

Сервер запустится по адресу `http://0.0.0.0:8000` (API доступно на `http://127.0.0.1:8000/api/v1`), при старте загрузит или обучит `FraudModel` и сохранит веса в `model_weights.json`.

### Запуск фронтенда

Во втором терминале перейдите в каталог `frontend` и запустите dev-сервер Trunk:

```bash
cd frontend
trunk serve
```

Веб-интерфейс откроется на `http://127.0.0.1:5173` (параметры заданы в `frontend/Trunk.toml`).

### Проверки и тесты

```bash
cargo check --workspace
cargo test --manifest-path backend/Cargo.toml
cargo check --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown
```

---

## Сценарий питч-демо (3 минуты)

Ниже — пошаговый тайминг живой демонстрации на хакатоне:

- **0:00 – 0:40 | Вход, согласие на аудит и старт рабочего пространства**
  - Открываем `http://127.0.0.1:5173`. На экране авторизации показываем переключатель `[ RU | EN ]` и автоматическое определение клиентского IP/страны через `GET /api/v1/network/ip`.
  - Регистрируем нового оператора (или входим под тестовым аккаунтом). Бэкенд автоматически генерирует и прогоняет через live-скорер 15 стартовых транзакций.
  - В модальном окне предсессионного согласия нажимаем **«Включить запись отчёта»** — дальнейшие действия будут фиксироваться в персональном журнале аудита.

- **0:40 – 1:30 | Dashboard и разбор инцидента в Drawer**
  - Показываем 4 KPI-карточки: общее число проверок, количество блокировок, предотвращённые потери в USD, среднюю задержку скоринга (мс) и метрику `ROC-AUC` модели.
  - Фильтруем таблицу по статусу `BLOCK` или `REVIEW` и открываем подозрительную транзакцию в правой боковой панели (`TransactionDrawer`).
  - Разбираем детализацию: `ML Score`, `Rule Score`, итоговый `Risk Score`, сетевые/устройственные атрибуты и отсортированные причины с источниками `[ML]` / `[RULE]`.
  - Вручную меняем вердикт через форму Override (например, на `APPROVE` с комментарием аналитика) — KPI и таблица обновляются без перезагрузки страницы.

- **1:30 – 2:20 | Simulator: сравнение легитимной операции и атаки**
  - Переходим в модуль **Simulator**. Выбираем пресет **«Легитимная покупка»**, подставляем текущий IP кнопкой **«Подставить мой IP»** и отправляем на проверку — получаем `APPROVE` за доли миллисекунды.
  - Далее выбираем пресет **«Кард-тестинг (Velocity)»** или **«Гео-мисматч + новое устройство»** и отправляем 2–3 раза подряд: демонстрируем, как `backend` вычисляет реальный `velocity_10m` по Firestore за последние 10 минут, срабатывают правила `VELOCITY_SPIKE` / `GEO_MISMATCH`, и critical override переводит транзакцию в `BLOCK`.

- **2:20 – 3:00 | Settings, Activity и технический итог**
  - В **Settings** корректируем порог `review_threshold` / `block_threshold` или вес одного из 7 правил и сохраняем профиль настроек в Firestore.
  - В **Activity** показываем статистику использования модулей, список IP-адресов сессии и хронологический лог действий; выгружаем отчёт в CSV.
  - Финал: акцентируем, что и WASM-интерфейс, и Axum API, и ML-ансамбль написаны на одном языке (Rust) без единой C-зависимости (`rustls`) и сторонних ML-сервисов.

---

## Команда

- Жанара (@batinmaster) — Project Manager
- Сальма (@salma_nazar) — Designer (UI/UX)
- Бегимай (@loatheoncyrillic) — Pitcher
- Бибол (@CiLaNiM) — Frontend-разработка
- Суля (@k_d_r_v) — Backend-разработка
