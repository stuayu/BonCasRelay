use boncasrelay_core::{
    backend::{Backend, Card, DualBackend},
    classify,
    config::Config,
    Kind, Result, INIT_PROBE,
};
use std::sync::{Arc, Mutex};

struct Stub {
    readers: Result<Vec<String>>,
    opened: Mutex<Vec<String>>,
}
impl Stub {
    fn new(readers: Result<&str>) -> Arc<Self> {
        Arc::new(Self {
            readers: readers.map(|name| vec![name.to_owned()]),
            opened: Mutex::default(),
        })
    }
}
impl Backend for Stub {
    fn readers(&self) -> Result<Vec<String>> {
        self.readers.clone()
    }
    fn open(&self, name: &str) -> Result<Box<dyn Card>> {
        self.opened.lock().unwrap().push(name.to_owned());
        Err("stub".into())
    }
}

#[test]
fn dual_backend_dispatches_by_prefix() {
    let (card, soft) = (Stub::new(Ok("Physical")), Stub::new(Ok("Virtual")));
    let dual = DualBackend::new(card.clone(), soft.clone());
    assert_eq!(dual.readers().unwrap(), ["Physical", "softcas:Virtual"]);
    assert!(dual.open("Physical").is_err());
    assert!(dual.open("softcas:Virtual").is_err());
    assert_eq!(*card.opened.lock().unwrap(), ["Physical"]);
    assert_eq!(*soft.opened.lock().unwrap(), ["Virtual"]);
}

#[test]
fn softcas_survives_missing_smart_card_service() {
    let dual = DualBackend::new(Stub::new(Err("down".into())), Stub::new(Ok("Virtual")));
    assert_eq!(dual.readers().unwrap(), ["softcas:Virtual"]);
}

#[test]
fn init_command_is_routed_as_bcas() {
    assert_eq!(classify(&INIT_PROBE), Kind::Bcas);
}

#[test]
fn softcas_library_is_relative_to_ini_and_survives_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("relay.ini");
    std::fs::write(&path, "[CardReader]\nSoftCasLibrary=softcas/winscard.dll\n").unwrap();
    let mut config = Config::default();
    config.load_file(&path).unwrap();
    let expected = dir.path().join("softcas/winscard.dll");
    assert_eq!(config.softcas.as_deref(), Some(expected.as_path()));
    config.save(&path).unwrap();
    let mut reloaded = Config::default();
    reloaded.load_file(&path).unwrap();
    assert_eq!(reloaded.softcas, config.softcas);
}
