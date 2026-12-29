use boncasrelay_core::{
    backend::{Backend, Card, DualBackend},
    classify, Kind, Result, INIT_PROBE,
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
fn dual_backend_keeps_names_and_dispatches() {
    let (card, soft) = (Stub::new(Ok("Physical")), Stub::new(Ok("Virtual")));
    let dual = DualBackend::new(card.clone(), soft.clone());
    assert_eq!(dual.readers().unwrap(), ["Physical", "Virtual"]);
    assert!(dual.open("Physical").is_err());
    assert!(dual.open("Virtual").is_err());
    assert_eq!(*card.opened.lock().unwrap(), ["Physical"]);
    assert_eq!(*soft.opened.lock().unwrap(), ["Virtual"]);
}

#[test]
fn extra_readers_survive_missing_smart_card_service() {
    let dual = DualBackend::new(Stub::new(Err("down".into())), Stub::new(Ok("Virtual")));
    assert_eq!(dual.readers().unwrap(), ["Virtual"]);
}

#[test]
fn init_command_is_routed_as_bcas() {
    assert_eq!(classify(&INIT_PROBE), Kind::Bcas);
}
