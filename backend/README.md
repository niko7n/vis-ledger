# vis_ledger_backend

## File Structure (temp)

```
.
├── Cargo.toml
├── src/
│   ├── main.rs          # Entry point (initializes DB and starts server)
│   ├── lib.rs           # Re-exports modules for integration tests
│   ├── domain/          # Core business logic & "What" (no Axum/SQL logic here)
│   │   ├── mod.rs
│   │   ├── transactions.rs
│   │   └── error.rs     # Core internal error types
│   ├── infra/           # Data persistence & "How"
│   │   ├── mod.rs
│   │   └── sqlite.rs    # SQLite pool and repository patterns
│   ├── web/             # API Layer (Axum specific)
│   │   ├── mod.rs
│   │   ├── handlers/    # Route handlers
│   │   ├── routes.rs    # Router definitions
│   │   └── response.rs  # IntoResponse implementations (your current logic)
│   └── parser/          # Parsing logic (isolated for unit testing)
│       ├── mod.rs
│       └── logic.rs
└── tests/               # Integration tests (black-box testing)
    └── health_check.rs
```

## API Routes

- GET `/api/v1/health`
- GET `/api/v1/db/{name}/download`
- POST `/api/v1/db/{name}/insert/csv`
