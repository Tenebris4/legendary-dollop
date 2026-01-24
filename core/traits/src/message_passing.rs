pub trait Sender<T> {
    fn send(&self, msg: T);
}

pub trait Receiver<T> {
    fn try_recv(&self) -> Option<T>;
}