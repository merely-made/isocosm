pub mod measure;
pub mod mix;
pub mod pack;
pub mod play;
pub mod process;
pub mod script;
pub mod stores;
pub mod table;

pub use mix::Key;

pub type KindId = u16;
pub const WIDEST: usize = 4;
pub type Part = (KindId, [i64; WIDEST]);
pub type Reads<'a> = [&'a [i64]; 3];

pub trait Store: Sized {
    const NAME: &'static str;
    const KINDS: &'static str;
    const RELATIONS: &'static str;
    const TRACKING: &'static str;

    fn new(words: &[u8], everywhere: &[bool], tracked: KindId) -> Self;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn spawn(&mut self, key: Key, site: u32, group: u32, parts: &[Part]);
    fn despawn(&mut self, key: Key) -> bool;
    fn contains(&self, key: Key) -> bool;

    fn insert(&mut self, key: Key, kind: KindId, value: &[i64]);
    fn remove(&mut self, key: Key, kind: KindId) -> bool;
    fn has(&self, key: Key, kind: KindId) -> bool;
    fn read(&self, key: Key, kind: KindId, out: &mut [i64]) -> bool;
    fn kinds_of(&self, key: Key, out: &mut Vec<KindId>);

    fn site_of(&self, key: Key) -> Option<u32>;
    fn group_of(&self, key: Key) -> Option<u32>;
    fn carrier_of(&self, key: Key) -> Option<Key>;
    fn set_site(&mut self, key: Key, site: u32);
    fn set_carrier(&mut self, key: Key, carrier: Option<Key>);
    fn carried(&self, carrier: Key, out: &mut Vec<Key>);

    fn keys<F: FnMut(Key)>(&self, f: F);
    fn keys_in_site(&self, site: u32, out: &mut Vec<Key>);

    fn each<F: FnMut(Key, &mut [i64], &Reads<'_>)>(&mut self, write: KindId, read: &[KindId], f: F);
    fn each_in_site<F: FnMut(Key, &mut [i64], &Reads<'_>)>(
        &mut self,
        site: u32,
        write: KindId,
        read: &[KindId],
        f: F,
    );
    fn each_carried<F: FnMut(Key, &mut [i64], &[i64])>(&mut self, write: KindId, carrier_kind: KindId, f: F);
    fn each_member<F: FnMut(u32, Key, &[i64])>(&self, kind: KindId, f: F);

    fn drain_changes(&mut self, out: &mut Vec<Key>);
    fn tidy(&mut self) {}
}
