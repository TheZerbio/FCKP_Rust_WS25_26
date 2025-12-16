#[derive(Debug)]
struct CloudStorage<S> {
    connection: S,
    local_data: String,
    remote_data: String,
}
#[derive(Debug)]
struct Connected;
#[derive(Debug)]
struct Disconnected;

impl <S> CloudStorage<S> {
    pub fn store_data(&mut self, data: &str) {
        self.local_data = data.into();
    }

    pub fn get_data(&self) -> &str {
        &self.local_data
    }
}

pub(crate) fn task2main() {
    let mut storage = CloudStorage::new();
    storage.store_data("Hello World!");
    let mut result = storage.establish_connection("secret");
    loop{
        match result{
            Ok(connection) => {
                let storage = connection;
                break;
            },
            Err(e) => {
                result = storage.establish_connection("secret2");
            }

        }
    }
    //storage.backup_data();
    //storage.close_connection();

}

impl CloudStorage<Disconnected>{
    pub fn new() -> Self {
        CloudStorage { connection: Disconnected, local_data: String::new(), remote_data: String::new() }
    }

    pub fn establish_connection(&mut self, password: &str) -> Result<CloudStorage<Connected>, CloudStorage<Disconnected>> {
        if password == "secret" {
            return Ok(CloudStorage{
                        connection: Connected,
                        local_data: self.local_data.clone(),
                        remote_data: self.local_data.clone()})
        } else {
            Err(Self{connection: Disconnected, local_data: self.local_data.clone(), remote_data: self.remote_data.clone()})
        }
    }
}

impl CloudStorage<Connected> {
    pub fn backup_data(&mut self) -> () {
        self.remote_data = self.local_data.clone();
    }

    pub fn restore_data(&mut self) -> () {
        self.local_data = self.remote_data.clone();
    }

    pub fn close_connection(&mut self) -> CloudStorage<Disconnected> {
        CloudStorage{connection: Disconnected, local_data: self.local_data.clone(), remote_data: self.remote_data.clone()}
    }

}

