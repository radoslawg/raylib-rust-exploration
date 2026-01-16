use fs_extra::dir::{CopyOptions, copy};
use std::env;
use std::path::PathBuf;

fn main() {
    // 1. Informujemy Cargo, żeby monitorowało folder "assets".
    // Dzięki temu, gdy dodasz tam plik, Cargo zauważy zmianę.
    println!("cargo:rerun-if-changed=assets");

    // 2. Pobieramy ścieżkę wyjściową (np. target/debug/build/PROJEKT/out)
    let out_dir = env::var("OUT_DIR").unwrap();

    // 3. Triki ze ścieżką, aby cofnąć się do głównego folderu profilu (target/debug lub target/release)
    // Musimy cofnąć się o 3 poziomy w górę z OUT_DIR.
    let mut target_dir = PathBuf::from(out_dir);
    target_dir.pop(); // wyjdź z 'out'
    target_dir.pop(); // wyjdź z 'identyfikator-builda'
    target_dir.pop(); // wyjdź z 'build'

    // Teraz target_dir to np. "target/debug"

    // 4. Konfiguracja kopiowania
    let mut options = CopyOptions::new();
    options.overwrite = true; // Nadpisuj pliki przy każdej zmianie
    options.copy_inside = true; // Kopiuj zawartość do folderu docelowego

    // 5. Wykonanie kopiowania
    // Kopiujemy folder "assets" do "target/debug" (lub release)
    let result = copy("assets", &target_dir, &options);

    // Opcjonalne: obsługa błędów, żeby build nie wywalił się "po cichu"
    if let Err(e) = result {
        panic!("Błąd podczas kopiowania plików statycznych: {}", e);
    }
}
