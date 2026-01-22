// Diagnostic tool to inspect DriveFS database contents
use rusqlite::{Connection, OpenFlags};
use std::path::PathBuf;

fn main() {
    // Use the first account's database
    let db_path = PathBuf::from(
        r"C:\Users\michaelw\AppData\Local\Google\DriveFS\105893257243011985500\metadata_sqlite_db"
    );

    println!("Opening database: {:?}\n", db_path);

    let conn = Connection::open_with_flags(
        &db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ).expect("Failed to open database");

    // Show schema
    println!("=== Items table schema ===");
    let mut stmt = conn.prepare("PRAGMA table_info(items)").unwrap();
    let cols = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(1)?,  // name
            row.get::<_, String>(2)?,  // type
        ))
    }).unwrap();

    for col in cols {
        let (name, typ) = col.unwrap();
        println!("  {} ({})", name, typ);
    }

    // Show some root-level items
    println!("\n=== Root-level items (parent_stable_id IS NULL) ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, i.is_folder, i.trashed, sp.parent_stable_id
        FROM items i
        LEFT JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE sp.parent_stable_id IS NULL AND i.trashed = 0
        LIMIT 20
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,      // stable_id
            row.get::<_, String>(1)?,   // id (cloud file ID)
            row.get::<_, String>(2)?,   // local_title
            row.get::<_, bool>(3)?,     // is_folder
            row.get::<_, bool>(4)?,     // trashed
            row.get::<_, Option<i64>>(5)?,  // parent_stable_id
        ))
    }).unwrap();

    for row in rows {
        let (stable_id, cloud_id, title, is_folder, trashed, parent) = row.unwrap();
        println!("  stable_id={}, cloud_id={}, title='{}', is_folder={}, trashed={}, parent={:?}",
                 stable_id, cloud_id, title, is_folder, trashed, parent);
    }

    // Show items with parent_stable_id = 0
    println!("\n=== Items with parent_stable_id = 0 ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, i.is_folder, sp.parent_stable_id
        FROM items i
        JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE sp.parent_stable_id = 0 AND i.trashed = 0
        LIMIT 10
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
            row.get::<_, i64>(4)?,
        ))
    }).unwrap();

    for row in rows {
        let (stable_id, cloud_id, title, is_folder, parent) = row.unwrap();
        println!("  stable_id={}, cloud_id={}, title='{}', is_folder={}, parent={}",
                 stable_id, cloud_id, title, is_folder, parent);
    }

    // Look for "TestExcelDeleteThis.xlsx" anywhere
    println!("\n=== Searching for 'TestExcelDeleteThis.xlsx' ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, i.is_folder, sp.parent_stable_id
        FROM items i
        LEFT JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE i.local_title LIKE '%TestExcel%' AND i.trashed = 0
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
            row.get::<_, Option<i64>>(4)?,
        ))
    }).unwrap();

    let mut found = false;
    for row in rows {
        found = true;
        let (stable_id, cloud_id, title, is_folder, parent) = row.unwrap();
        println!("  Found! stable_id={}, cloud_id={}, title='{}', is_folder={}, parent={:?}",
                 stable_id, cloud_id, title, is_folder, parent);
    }

    if !found {
        println!("  Not found in database");
    }

    // Show any "My Drive" entries
    println!("\n=== Items with 'My Drive' in title ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, i.is_folder, sp.parent_stable_id
        FROM items i
        LEFT JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE i.local_title LIKE '%My Drive%' AND i.trashed = 0
        LIMIT 10
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
            row.get::<_, Option<i64>>(4)?,
        ))
    }).unwrap();

    for row in rows {
        let (stable_id, cloud_id, title, is_folder, parent) = row.unwrap();
        println!("  stable_id={}, cloud_id={}, title='{}', is_folder={}, parent={:?}",
                 stable_id, cloud_id, title, is_folder, parent);
    }

    // Show children of "My Drive" (stable_id=101)
    println!("\n=== Items inside 'My Drive' folder (parent_stable_id=101) ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, i.is_folder
        FROM items i
        JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE sp.parent_stable_id = 101 AND i.trashed = 0
        ORDER BY i.is_folder DESC, i.local_title
        LIMIT 30
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
        ))
    }).unwrap();

    for row in rows {
        let (stable_id, cloud_id, title, is_folder) = row.unwrap();
        let type_str = if is_folder { "[FOLDER]" } else { "[FILE]  " };
        println!("  {} stable_id={}, cloud_id={}, title='{}'",
                 type_str, stable_id, cloud_id, title);
    }

    // Also search for any Excel files
    println!("\n=== All .xlsx files in database ===");
    let query = r#"
        SELECT i.stable_id, i.id, i.local_title, sp.parent_stable_id
        FROM items i
        LEFT JOIN stable_parents sp ON i.stable_id = sp.item_stable_id
        WHERE i.local_title LIKE '%.xlsx' AND i.trashed = 0
        LIMIT 20
    "#;

    let mut stmt = conn.prepare(query).unwrap();
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, Option<i64>>(3)?,
        ))
    }).unwrap();

    let mut found = false;
    for row in rows {
        found = true;
        let (stable_id, cloud_id, title, parent) = row.unwrap();
        println!("  stable_id={}, cloud_id={}, title='{}', parent={:?}",
                 stable_id, cloud_id, title, parent);
    }
    if !found {
        println!("  No .xlsx files found");
    }
}
