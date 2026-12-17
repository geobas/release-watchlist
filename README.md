# Laravel Rust Release Watchlist

A simple GitHub release watchlist built with Laravel Rust and SQLite. Add GitHub repositories using the `owner/repo` format and keep track of their latest releases.

## 🚀 Setup

1. Clone the repository

   ```bash
   git clone git@github.com:geobas/release-watchlist.git
   cd release-watchlist
   ```

2. Enable SQLite in `Cargo.toml`

   ```toml
   laravel-rust = { version = "0.3", features = ["database-sqlite", "redis", "sqs"] }
   ```

3. Configure the database in `.env`

   ```env
   DB_CONNECTION=sqlite
   DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
   SESSION_DRIVER=database
   ```

4. Run database migrations

   ```bash
   laravel migrate
   ```

5. Seed the watchlist

   ```bash
   laravel db:seed watchlist
   ```

6. Start the development server

   ```bash
   laravel serve
   ```

## 📘 How to Use the Application

1. Open your browser and go to: `http://127.0.0.1:8000/releases`
2. Enter a GitHub repository using the `owner/repo` format.
3. Click **Add repository** to save it to your watchlist.
4. View the latest releases of your watched repositories.
5. Your repositories remain saved in SQLite between application restarts.

## 🧪 Testing

Run the automated tests:

```bash
cargo test --test watchlist
```
