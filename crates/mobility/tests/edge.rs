use mobility::{Backend, MemoryBackend, Mobility, MobilityError};
use std::cell::Cell;

#[derive(Debug, Default)]
struct CountingBackend {
    inner: MemoryBackend,
    reads: Cell<usize>,
    writes: usize,
    deletes: usize,
}

impl Backend for CountingBackend {
    fn read(&self, id: u64, locale: &str, attribute: &str) -> Option<String> {
        self.reads.set(self.reads.get() + 1);
        self.inner.read(id, locale, attribute)
    }

    fn write(&mut self, id: u64, locale: &str, attribute: &str, value: &str) {
        self.writes += 1;
        self.inner.write(id, locale, attribute, value);
    }

    fn delete(&mut self, id: u64, locale: &str, attribute: &str) -> bool {
        self.deletes += 1;
        self.inner.delete(id, locale, attribute)
    }

    fn locales(&self, id: u64) -> Vec<String> {
        self.inner.locales(id)
    }
}

#[test]
fn custom_backends_can_be_wrapped_by_mobility() {
    let backend = CountingBackend::default();
    let mut mobility = Mobility::with_backend(backend, "en").add_fallback("fr");
    mobility.write(1, "en", "title", "Hello").unwrap();
    mobility.write(1, "fr", "title", "Bonjour").unwrap();
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Bonjour")
    );
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Bonjour")
    );
    assert_eq!(
        mobility.locales(1),
        vec!["en".to_string(), "fr".to_string()]
    );
    assert!(mobility.delete(1, "fr", "title"));
    assert_eq!(mobility.read(1, "fr", "title"), None);
    // One successful write per call, plus the delete above.
    assert_eq!(mobility.locales(1), vec!["en".to_string()]);
}

#[test]
fn custom_backend_call_counts_are_tracked() {
    let mut backend = CountingBackend::default();
    backend.write(2, "en", "title", "Hello");
    assert_eq!(backend.writes, 1);
    assert_eq!(backend.read(2, "en", "title").as_deref(), Some("Hello"));
    assert_eq!(backend.reads.get(), 1);
    assert!(backend.delete(2, "en", "title"));
    assert_eq!(backend.deletes, 1);
    assert_eq!(backend.locales(2), Vec::<String>::new());
}

#[test]
fn fallback_order_is_locale_then_fallbacks_then_default() {
    let mut mobility = Mobility::new("en")
        .add_fallback("fr")
        .add_fallback("es")
        .add_fallback("fr");
    assert_eq!(mobility.fallbacks, vec!["fr".to_string(), "es".to_string()]);
    mobility.write(1, "es", "title", "Hola").unwrap();
    mobility.write(1, "en", "title", "Hello").unwrap();
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Hola")
    );
    mobility.write(1, "fr", "title", "Bonjour").unwrap();
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Bonjour")
    );
    mobility.write(1, "de", "title", "Hallo").unwrap();
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Hallo")
    );
    assert_eq!(
        mobility.read_with_fallback(1, "it", "missing").as_deref(),
        None
    );
}

#[test]
fn requesting_the_default_locale_still_checks_configured_fallbacks() {
    let mut mobility = Mobility::new("en").add_fallback("fr");
    mobility.write(2, "fr", "title", "Bonjour").unwrap();
    assert_eq!(
        mobility.read_with_fallback(2, "en", "title").as_deref(),
        Some("Bonjour")
    );
    assert_eq!(mobility.read(2, "en", "title"), None);
}

#[test]
fn empty_string_values_are_present_and_do_not_fall_back() {
    let mut mobility = Mobility::new("en").add_fallback("fr");
    mobility.write(1, "de", "title", "").unwrap();
    mobility.write(1, "fr", "title", "Bonjour").unwrap();
    mobility.write(1, "en", "title", "Hello").unwrap();
    assert_eq!(mobility.read(1, "de", "title").as_deref(), Some(""));
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("")
    );
    assert_eq!(mobility.locales(1), vec!["de", "en", "fr"]);
    assert!(mobility.delete(1, "de", "title"));
    assert_eq!(mobility.locales(1), vec!["en", "fr"]);
    assert_eq!(
        mobility.read_with_fallback(1, "de", "title").as_deref(),
        Some("Bonjour")
    );
}

#[test]
fn invalid_keys_do_not_change_the_backend() {
    let mut mobility = Mobility::new("en");
    mobility.write(1, "en", "title", "Hello").unwrap();
    assert_eq!(
        mobility.write(1, "", "title", "x"),
        Err(MobilityError::EmptyLocale)
    );
    assert_eq!(
        mobility.write(1, "en", "", "x"),
        Err(MobilityError::EmptyAttribute)
    );
    assert_eq!(
        mobility.write(1, "", "", "x"),
        Err(MobilityError::EmptyLocale)
    );
    assert_eq!(mobility.locales(1), vec!["en".to_string()]);
    assert_eq!(mobility.read(1, "en", "title").as_deref(), Some("Hello"));
}

#[test]
fn keys_are_not_trimmed_or_case_folded() {
    let mut mobility = Mobility::new("en");
    mobility.write(1, "en", "title", "lower").unwrap();
    mobility.write(1, "EN", "title", "upper").unwrap();
    mobility.write(1, "en", "Title", "capital").unwrap();
    mobility.write(1, "en ", "title", "space").unwrap();
    assert_eq!(mobility.read(1, "en", "title").as_deref(), Some("lower"));
    assert_eq!(mobility.read(1, "EN", "title").as_deref(), Some("upper"));
    assert_eq!(mobility.read(1, "en", "Title").as_deref(), Some("capital"));
    assert_eq!(mobility.read(1, "en ", "title").as_deref(), Some("space"));
    assert_eq!(mobility.read(1, " en", "title"), None);
    assert_eq!(
        mobility.locales(1),
        vec!["EN".to_string(), "en".to_string(), "en ".to_string()]
    );
}

#[test]
fn delete_cleans_empty_locales_and_records() {
    let mut mobility = Mobility::new("en");
    mobility.write(1, "fr", "title", "Titre").unwrap();
    mobility.write(1, "fr", "body", "Corps").unwrap();
    mobility.write(2, "fr", "title", "Autre").unwrap();
    assert!(mobility.delete(1, "fr", "title"));
    assert_eq!(mobility.locales(1), vec!["fr".to_string()]);
    assert_eq!(mobility.read(1, "fr", "body").as_deref(), Some("Corps"));
    assert!(mobility.delete(1, "fr", "body"));
    assert!(mobility.locales(1).is_empty());
    assert!(!mobility.delete(1, "fr", "body"));
    assert_eq!(mobility.locales(2), vec!["fr".to_string()]);
    assert_eq!(mobility.read(2, "fr", "title").as_deref(), Some("Autre"));
}

#[test]
fn memory_backend_direct_operations_cover_all_trait_methods() {
    let mut backend = MemoryBackend::default();
    assert_eq!(backend.read(9, "en", "title"), None);
    assert!(!backend.delete(9, "en", "title"));
    backend.write(9, "ja", "title", "one");
    backend.write(9, "de", "title", "zwei");
    backend.write(9, "ja", "body", "two");
    assert_eq!(backend.locales(9), vec!["de".to_string(), "ja".to_string()]);
    backend.write(9, "ja", "body", "updated");
    assert_eq!(backend.read(9, "ja", "body").as_deref(), Some("updated"));
    assert_eq!(backend.locales(9).len(), 2);
    assert!(backend.delete(9, "ja", "title"));
    assert!(backend.delete(9, "ja", "body"));
    assert_eq!(backend.locales(9), vec!["de".to_string()]);
}

#[test]
fn with_backend_starts_without_fallbacks_and_can_add_them() {
    let mut backend = MemoryBackend::default();
    backend.write(5, "fr", "title", "Bonjour");
    let mobility = Mobility::with_backend(backend, "en");
    assert!(mobility.fallbacks.is_empty());
    assert_eq!(mobility.default_locale, "en");
    assert_eq!(
        mobility.read_with_fallback(5, "de", "title").as_deref(),
        None
    );
    let mobility = mobility.add_fallback("fr");
    assert_eq!(
        mobility.read_with_fallback(5, "de", "title").as_deref(),
        Some("Bonjour")
    );
}

#[test]
fn overwriting_translation_keeps_other_attributes_and_locales() {
    let mut mobility = Mobility::new("en");
    mobility.write(3, "en", "title", "Old").unwrap();
    mobility.write(3, "en", "body", "Body").unwrap();
    mobility.write(3, "fr", "title", "Titre").unwrap();
    mobility.write(3, "en", "title", "New").unwrap();
    assert_eq!(mobility.read(3, "en", "title").as_deref(), Some("New"));
    assert_eq!(mobility.read(3, "en", "body").as_deref(), Some("Body"));
    assert_eq!(mobility.read(3, "fr", "title").as_deref(), Some("Titre"));
    assert_eq!(
        mobility.locales(3),
        vec!["en".to_string(), "fr".to_string()]
    );
}

#[test]
fn locales_are_isolated_per_record() {
    let mut mobility = Mobility::new("en");
    mobility.write(1, "de", "title", "Eins").unwrap();
    mobility.write(1, "fr", "title", "Un").unwrap();
    mobility.write(2, "es", "title", "Uno").unwrap();
    assert_eq!(
        mobility.locales(1),
        vec!["de".to_string(), "fr".to_string()]
    );
    assert_eq!(mobility.locales(2), vec!["es".to_string()]);
    assert!(mobility.locales(3).is_empty());
}

#[test]
fn error_messages_are_stable() {
    assert_eq!(MobilityError::EmptyLocale.to_string(), "locale is empty");
    assert_eq!(
        MobilityError::EmptyAttribute.to_string(),
        "attribute is empty"
    );
    fn assert_error<T: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<MobilityError>();
}
