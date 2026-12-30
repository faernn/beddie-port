//! A coarser texture copied out of a finer one on the card (`LARP_BEDDIE_FINER`).
use super::*;

const CONTENT: Content = Content { path: 3, index: 2 };

fn name(first: u32) -> Name {
    Name { path: CONTENT.path, index: CONTENT.index, first }
}

/// A handle of a texture of seven levels and `slices` slices that shows nothing yet.
fn handle(slices: u32) -> Record {
    let key = [3, 0, 0, 0, 64, 0, 64, 0x70000 | slices, 28, 1, 0, 0x109, 0, 0];
    Record {
        range: Range {
            kind: Kind::InPlace,
            texinfo: 0,
            class: 0,
            desc: key,
            first: 0,
            size: crate::texevents::handle_shape(&key, 0).unwrap().layout().size,
            cpu_read: false,
            shifted: false,
            content: Some(CONTENT),
        },
        key,
        shown: None,
        shown_name: None,
        shown_whole: false,
        shown_hashes: None,
        target: 7,
        changes: VecDeque::new(),
        next_change: 0,
        cpu_slices: BTreeMap::new(),
        cpu_image: None,
        loaded: None,
    }
}

fn texture(key: &[u32; 14], first: u32) -> (Arc<Shape>, Arc<Hosted>) {
    let shape = crate::texevents::handle_shape(key, first).unwrap();
    let hosted = Hosted::of_shape_for_test(&shape);
    (shape, hosted)
}

/// A change to the levels from `first` on, filled out of a finer one: as
/// [`open_change_with`] opens it (which needs a device for the texture).
fn open(store: &mut Store, r: &mut Record, first: u32) -> Option<Arc<Hosted>> {
    let (shape, hosted) = texture(&r.key, first);
    let (finer, found_hashes) = store.find_finer(name(first), &r.key, &shape, &hosted, |_| true)?;
    r.changes.push_back(Change {
        id: r.next_change,
        first,
        new: (first, 7),
        shape: Some(shape),
        hosted: Some(hosted.clone()),
        open: 0,
        issued: true,
        done: PieceMasks::new(),
        name: Some(name(first)),
        found: false,
        found_hashes,
        finer: Some(finer),
        hashes: Hashes::new(),
    });
    r.next_change += 1;
    r.target = first;
    Some(hosted)
}

type Shown = Vec<(u32, Arc<Hosted>, Vec<Op>)>;

fn advance_and_watch(store: &mut Store, r: &mut Record) -> Shown {
    let mut shown = Shown::new();
    advance_with(store, HANDLE, r, |_, _, first, _, hosted, ops| shown.push((first, hosted, ops)));
    shown
}

fn users(store: &Store, first: u32) -> Option<u32> {
    store.by_name.get(&name(first)).map(|s| s.users)
}

#[test]
fn every_level_and_slice_comes_out_of_the_nearest_finer_texture() {
    for slices in [1, 3] {
        let mut store = Store::default();
        let mut r = handle(slices);
        let (_, finest) = texture(&r.key, 0);
        let (_, finer) = texture(&r.key, 1);
        assert!(store.enter(name(0), r.key, &finest, None));
        assert!(store.enter(name(1), r.key, &finer, None));
        let new = open(&mut store, &mut r, 3).unwrap();
        assert!(r.changes[0].answered());
        assert_eq!((users(&store, 0), users(&store, 1)), (Some(1), Some(2)));
        let shown = advance_and_watch(&mut store, &mut r);
        let [(3, hosted, ops)] = &shown[..] else { panic!("{}", shown.len()) };
        assert!(Arc::ptr_eq(hosted, &new));
        let [Op::Copy { from, into, subresources }] = &ops[..] else { panic!("not one copy") };
        assert!(Arc::ptr_eq(from, &finer) && Arc::ptr_eq(into, &new));
        // Levels 3 to 6: places 2 to 5 of the six there, 0 to 3 of the four here.
        let mut expected = Vec::new();
        for level in 3..7 {
            for slice in 0..slices {
                expected.push((slice * 6 + level - 1, slice * 4 + level - 3));
            }
        }
        assert_eq!(*subresources, expected);
        // It is the store's from now on, and the finer one is let go.
        assert_eq!((users(&store, 1), users(&store, 3)), (Some(1), Some(1)));
        assert!(r.shown_whole && r.shown_name == Some(name(3)));
        assert!(r.shown.as_ref().is_some_and(|(first, _, h)| *first == 3 && Arc::ptr_eq(h, &new)));
    }
}

#[test]
fn a_coarser_one_another_description_or_one_not_made_is_never_taken() {
    let mut store = Store::default();
    let r = handle(1);
    let (shape, hosted) = texture(&r.key, 2);
    let (_, coarser) = texture(&r.key, 4);
    assert!(store.enter(name(4), r.key, &coarser, None));
    let look = |store: &mut Store, made: bool| store.find_finer(name(2), &r.key, &shape, &hosted, |_| made).is_some();
    assert!(!look(&mut store, true));
    let mut other = r.key;
    other[4] = 128;
    let (_, finer) = texture(&other, 1);
    assert!(store.enter(name(1), other, &finer, None));
    assert!(!look(&mut store, true));
    let (_, finest) = texture(&r.key, 0);
    assert!(store.enter(name(0), r.key, &finest, None));
    assert!(!look(&mut store, false));
    assert_eq!(users(&store, 0), Some(1));
    assert!(look(&mut store, true));
}

#[test]
fn a_finer_texture_that_lacks_a_slice_is_not_taken() {
    let mut store = Store::default();
    let one = handle(1);
    let r = handle(3);
    // (The store's texture says the same description but holds one slice.)
    let (_, short) = texture(&one.key, 1);
    assert!(store.enter(name(1), r.key, &short, None));
    let (shape, hosted) = texture(&r.key, 3);
    assert!(store.find_finer(name(3), &r.key, &shape, &hosted, |_| true).is_none());
    assert_eq!(users(&store, 1), Some(1));
}

#[test]
fn a_dropped_change_lets_its_finer_texture_go() {
    // The handle is released before the change completes.
    let mut store = Store::default();
    let mut r = handle(1);
    let (_, finer) = texture(&r.key, 1);
    assert!(store.enter(name(1), r.key, &finer, None));
    open(&mut store, &mut r, 3).unwrap();
    let_go(&mut store, &r);
    assert_eq!(users(&store, 1), Some(1));
    // The host has no memory for the coarser texture: what was shown stays.
    let mut r = handle(1);
    open(&mut store, &mut r, 3).unwrap().failed_for_test();
    assert!(advance_and_watch(&mut store, &mut r).is_empty());
    assert_eq!((users(&store, 1), users(&store, 3)), (Some(1), None));
    assert!(r.shown.is_none() && r.changes.is_empty());
}

#[test]
fn the_texture_shown_before_is_let_go_and_the_order_of_changes_holds() {
    let mut store = Store::default();
    let mut r = handle(1);
    let (_, finest) = texture(&r.key, 0);
    assert!(store.enter(name(0), r.key, &finest, None));
    let (shape, old) = texture(&r.key, 5);
    assert!(store.enter(name(5), r.key, &old, None));
    r.shown = Some((5, shape, old.clone()));
    (r.shown_name, r.shown_whole) = (Some(name(5)), true);
    open(&mut store, &mut r, 3).unwrap();
    r.changes[0].issued = false;
    open(&mut store, &mut r, 2).unwrap();
    // The later one waits for the one before it.
    assert!(advance_and_watch(&mut store, &mut r).is_empty());
    r.changes[0].issued = true;
    let firsts: Vec<u32> = advance_and_watch(&mut store, &mut r).iter().map(|s| s.0).collect();
    assert_eq!(firsts, [3, 2]);
    // (With no texture behind them, those let go leave the store.)
    assert_eq!((users(&store, 0), users(&store, 5), users(&store, 3), users(&store, 2)), (Some(1), None, None, Some(1)));
}

#[test]
fn the_texture_is_made_off_the_titles_thread() {
    let mut store = Store::default();
    let mut r = handle(1);
    let (_, finer) = texture(&r.key, 1);
    assert!(store.enter(name(1), r.key, &finer, None));
    let new = open(&mut store, &mut r, 3).unwrap();
    let pending = advance_ready(&mut store, HANDLE, &mut r).unwrap();
    assert!(pending.drop_only && Arc::ptr_eq(&pending.hosted, &new));
    assert_eq!(r.changes[0].open, 1);
}
