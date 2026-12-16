use mobility::{Backend, MemoryBackend, Mobility, MobilityError};

#[test]
fn stores_and_reads_per_locale() {
    let mut mobility = Mobility::new("en");
    mobility.write(1, "en", "title", "Hello").unwrap();
    mobility.write(1, "fr", "title", "Bonjour").unwrap();
    mobility.write(1, "en", "body", "Body").unwrap();
    mobility.write(2, "de", "title", "Hallo").unwrap();
    assert_eq!(mobility.read(1, "en", "title").as_deref(), Some("Hello"));
    assert_eq!(mobility.read(1, "fr", "title").as_deref(), Some("Bonjour"));
    assert_eq!(mobility.read(1, "de", "title"), None);
    assert_eq!(mobility.read(9, "en", "title"), None);
    assert_eq!(
        mobility.locales(1),
        vec!["en".to_string(), "fr".to_string()]
    );
    assert_eq!(mobility.locales(2), vec!["de".to_string()]);
    assert!(mobility.locales(9).is_empty());
    mobility.write(1, "fr", "title", "Salut").unwrap();
    assert_eq!(mobility.read(1, "fr", "title").as_deref(), Some("Salut"));
    assert_eq!(mobility.locales(1).len(), 2);
}

#[test]
fn falls_back_in_configured_order_then_default() {
    let mut mobility = Mobility::new("en")
        .add_fallback("fr")
        .add_fallback("es")
        .add_fallback("fr");
    assert_eq!(mobility.fallbacks, vec!["fr".to_string(), "es".to_string()]);
    mobility.write(1, "en", "title", "Hello").unwrap();
    mobility.write(1, "es", "title", "Hola").unwrap();
    mobility.write(1, "fr", "title", "Bonjour").unwrap();
    assert_eq!(
        mobility.read_with_fallback(1, "fr", "title").as_deref(),
        Some("Bonjour")
    );
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Bonjour")
    );
    mobility.delete(1, "fr", "title");
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Hola")
    );
    mobility.delete(1, "es", "title");
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Hello")
    );
    assert_eq!(
        mobility.read_with_fallback(1, "en", "title").as_deref(),
        Some("Hello")
    );
    assert_eq!(mobility.read_with_fallback(1, "de", "body"), None);
}

#[test]
fn validates_keys_and_deletes_and_backend_locales() {
    let mut mobility = Mobility::new("en");
    assert_eq!(
        mobility.write(1, "", "title", "x"),
        Err(MobilityError::EmptyLocale)
    );
    assert_eq!(
        mobility.write(1, "en", "", "x"),
        Err(MobilityError::EmptyAttribute)
    );
    assert_eq!(mobility.read(1, "en", "title"), None);
    assert!(!mobility.delete(1, "en", "title"));
    mobility.write(1, "en", "title", "Hello").unwrap();
    assert!(mobility.delete(1, "en", "title"));
    assert_eq!(mobility.read(1, "en", "title"), None);
    let mut backend = MemoryBackend::default();
    backend.write(7, "ja", "title", "\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}");
    let mobility = Mobility::with_backend(backend, "en");
    assert_eq!(
        mobility.read(7, "ja", "title").as_deref(),
        Some("\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}")
    );
    assert_eq!(mobility.locales(7), vec!["ja".to_string()]);
}
