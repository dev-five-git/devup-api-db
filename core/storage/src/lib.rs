// model storage

pub static MODEL_STORAGE: Lazy<Mutex<HashMap<String, DevupModel>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
