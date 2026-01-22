use std::{
    cell::UnsafeCell,
    sync::atomic::{AtomicUsize, Ordering},
};

pub struct SPSCLockfreeQueue<T, const N: usize> {
    pub ringbuffer: UnsafeCell<[Option<T>; N]>,
    pub tail: AtomicUsize,
    pub head: AtomicUsize,
}

impl<T: Send + Sync, const N: usize> SPSCLockfreeQueue<T, N> {
    pub const fn new() -> Self
    where
        T: Copy,
    {
        Self {
            ringbuffer: UnsafeCell::new([None; N]),
            tail: AtomicUsize::new(0),
            head: AtomicUsize::new(0),
        }
    }

    pub fn read(&self) -> Result<Option<T>, QueueError>
    where
        T: Copy,
    {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Acquire);

        if head == tail {
            // buffer is empty
            return Err(QueueError::IsEmpty);
        }

        self.tail.store((tail + 1) % N, Ordering::Relaxed);

        let buffer = unsafe { &mut *self.ringbuffer.get() };

        Ok(buffer[tail])
    }

    //               (head, tail)
    //                 |
    // ring buffer: [None, None, None, None]
    // write -> head = 0 [A, None, None, None], head += 1
    // repeat
    // write -> head = 3 [A, B, C, D], head += 1
    // write -> head = 0 -> is full, cant write
    #[inline]
    pub fn push(&self, value: T) -> Result<(), QueueError> {
        let head = self.head.load(Ordering::Acquire);
        let next = (head + 1) % N;
        let tail = self.tail.load(Ordering::Acquire);

        if next == tail {
            return Err(QueueError::IsFull);
        }

        let buffer = unsafe { &mut *self.ringbuffer.get() };

        buffer[head] = Some(value);
        self.head.store(next, Ordering::Release);
        Ok(())
    }
}

unsafe impl<T: Send, const N: usize> Send for SPSCLockfreeQueue<T, N> {}
unsafe impl<T: Send, const N: usize> Sync for SPSCLockfreeQueue<T, N> {}

#[derive(Debug)]
pub enum QueueError {
    IsFull,
    IsEmpty,
}

#[cfg(test)]
mod tests {
    use std::{
        sync::Arc,
        thread::{self},
    };

    use super::*;

    #[derive(Copy, Clone, Debug)]
    pub struct Order {
        order_id: u64,
        price: f64,
    }

    const N: usize = 4;

    #[test]
    fn test_multithreaded_queue() {
        let queue: Arc<SPSCLockfreeQueue<Order, N>> = Arc::new(SPSCLockfreeQueue::new());

        let q1 = queue.clone();
        let q2 = queue.clone();

        let t1 = thread::spawn(move || {
            q1.push(Order {
                order_id: 1,
                price: 10.0,
            });
        });

        let t2 = thread::spawn(move || {
            // Spin until data is available
            loop {
                if let Ok(Some(order)) = q2.read() {
                    assert_eq!(order.price, 10.0);
                    println!("{:?}", order);
                    break;
                }
                std::hint::spin_loop();
            }
        });

        t1.join().unwrap();
        t2.join().unwrap();
    }

    #[test]
    fn test_large_scale_spsc_queue() {
        const QUEUE_CAPACITY: usize = 1024;
        const NUM_ITEMS: usize = 250_000;
        let queue: Arc<SPSCLockfreeQueue<Order, QUEUE_CAPACITY>> =
            Arc::new(SPSCLockfreeQueue::new());

        let producer_queue = queue.clone();
        let producer_handle = thread::spawn(move || {
            for i in 0..NUM_ITEMS {
                let order = Order {
                    order_id: i as u64,
                    price: i as f64,
                };
                while producer_queue.push(order).is_err() {
                    // spin if the queue is full
                    std::hint::spin_loop();
                }
            }
        });

        let consumer_queue = queue.clone();
        let consumer_handle = thread::spawn(move || {
            let mut received_count = 0;
            while received_count < NUM_ITEMS {
                match consumer_queue.read() {
                    Ok(Some(order)) => {
                        assert_eq!(order.order_id, received_count as u64);
                        assert_eq!(order.price, received_count as f64);
                        received_count += 1;
                    }
                    _ => {
                        // This will spin on Err(IsEmpty) and Ok(None)
                        std::hint::spin_loop();
                    }
                }
            }
            received_count
        });

        producer_handle.join().unwrap();
        let received_count = consumer_handle.join().unwrap();

        assert_eq!(received_count, NUM_ITEMS);

        // Final check to make sure the queue is empty
        assert!(matches!(queue.read(), Err(QueueError::IsEmpty)));
    }
}
