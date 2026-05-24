# todo-rest-api
A Todo List REST API built with Rust (Actix-web), PostgreSQL, and SeaORM, following a strict layered clean architecture design.


# Todo REST API

A clean architecture Todo REST API built with Rust, Actix-web, PostgreSQL, SeaORM, and Swagger/OpenAPI documentation.

## 🚀 Tech Stack

- Rust
- Actix-web
- PostgreSQL
- SeaORM
- Utoipa (Swagger/OpenAPI)

---

# 📁 Project Structure

```text
todo-rest-api/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── .env.example
├── README.md
│
└── src/
    ├── main.rs
    ├── route.rs
    ├── docs.rs
    │
    ├── entities/
    │   ├── mod.rs
    │   ├── prelude.rs
    │   └── todos.rs
    │
    ├── repo/
    │   ├── mod.rs
    │   └── todo_repo.rs
    │
    ├── usecase/
    │   ├── mod.rs
    │   └── todo_usecase.rs
    │
    └── api/
        ├── mod.rs
        ├── handler/
        │   ├── mod.rs
        │   └── todo_handler.rs
        │
        └── dto/
            ├── mod.rs
            └── todo_dto.rs
```

---

# 🗄 Database Setup

Create the database:

```sql
CREATE DATABASE todo_db;
```

Create the todos table:

```sql
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE todos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title TEXT NOT NULL,
    done BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ DEFAULT NOW()
);
```

---

# ⚙️ Environment Variables

Create a `.env` file:

```env
DATABASE_URL=postgres://postgres:YOUR_PASSWORD@localhost:5433/todo_db
HOST=127.0.0.1
PORT=8080
```

---

# 📦 Install Dependencies

```bash
cargo build
```

---

# 🔄 Generate SeaORM Entities

Install SeaORM CLI:

```bash
cargo install sea-orm-cli
```

Generate entities:

```bash
sea-orm-cli generate entity \
-u 'postgres://postgres:YOUR_PASSWORD@localhost:5433/todo_db' \
-o src/entities \
--max-connections 1 \
--acquire-timeout 120 \
--with-serde both
```

---

# ▶️ Run the Project

```bash
cargo run
```

Server runs at:

```text
http://127.0.0.1:8080
```

Swagger UI:

```text
http://127.0.0.1:8080/swagger-ui/
```

---

# 📚 API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| POST | /api/todos | Create todo |
| GET | /api/todos | Get all todos |
| GET | /api/todos/{id} | Get todo by ID |
| PATCH | /api/todos/{id}/done | Mark todo as done |
| DELETE | /api/todos/{id} | Delete todo |

---

# ✅ Features

- Clean Architecture
- Layered Design
- PostgreSQL Integration
- SeaORM Entity Generation
- Swagger/OpenAPI Documentation
- JSON Error Handling
- UUID-based Todos

---

# 👨‍💻 Author

Anord Jailos Mfilinge