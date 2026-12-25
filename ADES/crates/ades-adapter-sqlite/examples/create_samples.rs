use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("repository root");
    let samples = root.join("samples");
    fs::create_dir_all(&samples).expect("create samples directory");

    write_sqlite(
        &samples.join("healthy.sqlite"),
        "
        PRAGMA foreign_keys = ON;
        CREATE TABLE customers (
            id INTEGER PRIMARY KEY,
            email TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL
        );
        CREATE TABLE orders (
            id INTEGER PRIMARY KEY,
            customer_id INTEGER NOT NULL REFERENCES customers(id),
            total REAL NOT NULL
        );
        CREATE INDEX idx_orders_customer ON orders(customer_id);
        INSERT INTO customers(id, email, name) VALUES
            (1, 'alice@example.test', 'Alice'),
            (2, 'bob@example.test', 'Bob');
        INSERT INTO orders(id, customer_id, total) VALUES
            (1, 1, 10.5),
            (2, 2, 20.0);
        ",
    );

    write_sqlite(
        &samples.join("no_pk.sqlite"),
        "
        CREATE TABLE widgets (
            id INTEGER,
            name TEXT
        );
        INSERT INTO widgets(id, name) VALUES (1, 'a'), (2, 'b');
        ",
    );

    write_sqlite(
        &samples.join("fk_non_unique.sqlite"),
        "
        PRAGMA foreign_keys = OFF;
        CREATE TABLE parents (
            id INTEGER,
            code TEXT
        );
        CREATE TABLE children (
            id INTEGER PRIMARY KEY,
            parent_id INTEGER REFERENCES parents(id)
        );
        INSERT INTO parents(id, code) VALUES (1, 'p1');
        INSERT INTO children(id, parent_id) VALUES (1, 1);
        ",
    );

    write_sqlite(&samples.join("empty.sqlite"), "VACUUM;");

    fs::write(samples.join("corrupt.sqlite"), b"this is not a sqlite database").expect("write corrupt sample");

    println!(
        "created sample databases in {}",
        samples.display()
    );
}

fn write_sqlite(path: &Path, sql: &str) {
    if path.exists() {
        fs::remove_file(path).expect("remove old sample");
    }
    let conn = rusqlite::Connection::open(path).expect("open sample database");
    conn.execute_batch(sql).expect("execute sample SQL");
    conn.close().expect("close sample database");
}
