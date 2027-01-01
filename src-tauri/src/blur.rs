//! Asks the compositor to blur the desktop behind the window, for the look Glass.
//!
//! On Wayland that is the protocol `ext-background-effect-v1`. GTK 3 does not know it, so the few calls are made here with
//! libwayland, which GTK has loaded anyway. Everything in this file runs on the main thread.

use gtk::glib::object::ObjectType;
use gtk::prelude::*;
use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::ptr::{null, null_mut};

type Proxy = *mut c_void;

#[repr(C)]
struct Interface {
    name: *const c_char,
    version: c_int,
    method_count: c_int,
    methods: *const Message,
    event_count: c_int,
    events: *const Message,
}

#[repr(C)]
struct Message {
    name: *const c_char,
    signature: *const c_char,
    types: *const *const Interface,
}

#[link(name = "wayland-client")]
extern "C" {
    static wl_registry_interface: Interface;
    static wl_region_interface: Interface;
    static wl_surface_interface: Interface;
    fn wl_display_create_queue(display: Proxy) -> *mut c_void;
    fn wl_display_roundtrip_queue(display: Proxy, queue: *mut c_void) -> c_int;
    fn wl_proxy_create_wrapper(proxy: Proxy) -> Proxy;
    fn wl_proxy_wrapper_destroy(proxy: Proxy);
    fn wl_proxy_set_queue(proxy: Proxy, queue: *mut c_void);
    fn wl_proxy_get_version(proxy: Proxy) -> u32;
    fn wl_proxy_add_listener(proxy: Proxy, listener: *const c_void, data: *mut c_void) -> c_int;
    fn wl_proxy_marshal_flags(proxy: Proxy, opcode: u32, interface: *const Interface, version: u32, flags: u32, ...) -> Proxy;
}

// the numbers of the requests, as in the descriptions of the protocols
const DISPLAY_GET_REGISTRY: u32 = 1;
const REGISTRY_BIND: u32 = 0;
const COMPOSITOR_CREATE_REGION: u32 = 1;
const REGION_DESTROY: u32 = 0;
const REGION_ADD: u32 = 1;
const MANAGER_GET_EFFECT: u32 = 1;
const EFFECT_DESTROY: u32 = 0;
const EFFECT_SET_BLUR_REGION: u32 = 1;
const DESTROY: u32 = 1; // WL_MARSHAL_FLAG_DESTROY
const CAN_BLUR: u32 = 1;
const MANAGER: &CStr = c"ext_background_effect_manager_v1";

/// What the registry and the manager tell, filled in while looking.
#[derive(Default)]
struct Found {
    manager: Option<(Proxy, *const Interface)>,
    blurs: bool,
}

#[repr(C)]
struct RegistryListener {
    global: unsafe extern "C" fn(*mut c_void, Proxy, u32, *const c_char, u32),
    remove: unsafe extern "C" fn(*mut c_void, Proxy, u32),
}
#[repr(C)]
struct ManagerListener {
    capabilities: unsafe extern "C" fn(*mut c_void, Proxy, u32),
}
static REGISTRY: RegistryListener = RegistryListener { global, remove };
static CAPABILITIES: ManagerListener = ManagerListener { capabilities };

unsafe extern "C" fn global(data: *mut c_void, registry: Proxy, name: u32, interface: *const c_char, _version: u32) {
    let found = &mut *(data as *mut Found);
    if CStr::from_ptr(interface) == MANAGER && found.manager.is_none() {
        let kind = describe();
        let manager = wl_proxy_marshal_flags(registry, REGISTRY_BIND, kind, 1, 0, name, MANAGER.as_ptr(), 1u32, null::<c_void>());
        found.manager = (!manager.is_null()).then_some((manager, kind));
    }
}
unsafe extern "C" fn remove(_: *mut c_void, _: Proxy, _: u32) {}
unsafe extern "C" fn capabilities(data: *mut c_void, _: Proxy, flags: u32) {
    (*(data as *mut Found)).blurs = flags & CAN_BLUR != 0;
}

/// The protocol as libwayland wants to have it described. It has to stay there as long as the app runs.
unsafe fn describe() -> *const Interface {
    fn keep<T>(v: T) -> *const T {
        Box::leak(Box::new(v))
    }
    let none: *const *const Interface = keep([null::<Interface>(); 2]) as *const _;
    let region = keep([&raw const wl_region_interface]) as *const _;
    let effect = keep(Interface {
        name: c"ext_background_effect_surface_v1".as_ptr(),
        version: 1,
        method_count: 2,
        methods: keep([
            Message { name: c"destroy".as_ptr(), signature: c"".as_ptr(), types: none },
            Message { name: c"set_blur_region".as_ptr(), signature: c"?o".as_ptr(), types: region },
        ]) as *const _,
        event_count: 0,
        events: null(),
    });
    let both = keep([effect, &raw const wl_surface_interface]) as *const _;
    EFFECT.with(|e| *e.borrow_mut() = effect);
    keep(Interface {
        name: MANAGER.as_ptr(),
        version: 1,
        method_count: 2,
        methods: keep([
            Message { name: c"destroy".as_ptr(), signature: c"".as_ptr(), types: none },
            Message { name: c"get_background_effect".as_ptr(), signature: c"no".as_ptr(), types: both },
        ]) as *const _,
        event_count: 1,
        events: keep([Message { name: c"capabilities".as_ptr(), signature: c"u".as_ptr(), types: none }]) as *const _,
    })
}

struct Blur {
    manager: Proxy,
    compositor: Proxy,
    /// The surface and its effect. A surface can have only one.
    effect: Option<(Proxy, Proxy)>,
    on: bool,
}

thread_local! {
    static EFFECT: RefCell<*const Interface> = const { RefCell::new(null()) };
    /// None: not asked yet. Some(None): this desktop cannot do it.
    static BLUR: RefCell<Option<Option<Blur>>> = const { RefCell::new(None) };
}

/// Once, in a queue of its own, so that nothing of GTK is handled in between.
fn look() -> Option<Blur> {
    let display = gtk::gdk::Display::default()?;
    if display.type_().name() != "GdkWaylandDisplay" {
        return None;
    }
    unsafe {
        let gdk = display.as_ptr() as *mut gdk_wayland_sys::GdkWaylandDisplay;
        let wl = gdk_wayland_sys::gdk_wayland_display_get_wl_display(gdk) as Proxy;
        let compositor = gdk_wayland_sys::gdk_wayland_display_get_wl_compositor(gdk) as Proxy;
        if wl.is_null() || compositor.is_null() {
            return None;
        }
        let queue = wl_display_create_queue(wl);
        let wrapped = wl_proxy_create_wrapper(wl);
        wl_proxy_set_queue(wrapped, queue);
        let registry = wl_proxy_marshal_flags(wrapped, DISPLAY_GET_REGISTRY, &raw const wl_registry_interface, wl_proxy_get_version(wrapped), 0, null::<c_void>());
        wl_proxy_wrapper_destroy(wrapped);
        // the listeners keep this address, and the manager can tell something later on
        let found = Box::into_raw(Box::<Found>::default());
        wl_proxy_add_listener(registry, &raw const REGISTRY as *const c_void, found as *mut c_void);
        wl_display_roundtrip_queue(wl, queue);
        let (manager, _) = (*found).manager?;
        wl_proxy_add_listener(manager, &raw const CAPABILITIES as *const c_void, found as *mut c_void);
        wl_display_roundtrip_queue(wl, queue);
        (*found).blurs.then_some(Blur { manager, compositor, effect: None, on: false })
    }
}

fn with<T>(f: impl FnOnce(Option<&mut Blur>) -> T) -> T {
    BLUR.with(|b| f(b.borrow_mut().get_or_insert_with(look).as_mut()))
}

/// Can this desktop blur what is behind a window?
pub fn available() -> bool {
    with(|b| b.is_some())
}

/// Follows the window: its size can change, and its surface can be made anew.
pub fn follow(window: &gtk::ApplicationWindow) {
    window.connect_size_allocate(|w, _| apply(w));
    window.connect_map(apply);
    window.connect_unmap(|_| with(|b| b.map(drop_effect).unwrap_or(())));
}

pub fn set(window: &gtk::ApplicationWindow, on: bool) {
    with(|b| b.map(|b| b.on = on).unwrap_or(()));
    apply(window);
}

fn drop_effect(b: &mut Blur) {
    if let Some((_, effect)) = b.effect.take() {
        unsafe { wl_proxy_marshal_flags(effect, EFFECT_DESTROY, null(), 1, DESTROY) };
    }
}

fn apply(window: &gtk::ApplicationWindow) {
    with(|b| {
        let (Some(b), Some(inner)) = (b, window.window()) else { return };
        if b.effect.is_none() && !b.on {
            return;
        }
        unsafe {
            let surface = gdk_wayland_sys::gdk_wayland_window_get_wl_surface(inner.as_ptr() as *mut _) as Proxy;
            if surface.is_null() {
                return;
            }
            if b.effect.is_some_and(|(s, _)| s != surface) {
                drop_effect(b);
            }
            let (_, effect) = *b.effect.get_or_insert_with(|| {
                let kind = EFFECT.with(|e| *e.borrow());
                (surface, wl_proxy_marshal_flags(b.manager, MANAGER_GET_EFFECT, kind, 1, 0, null::<c_void>(), surface))
            });
            let mut region: Proxy = null_mut();
            if b.on {
                region = wl_proxy_marshal_flags(b.compositor, COMPOSITOR_CREATE_REGION, &raw const wl_region_interface, wl_proxy_get_version(b.compositor), 0, null::<c_void>());
                wl_proxy_marshal_flags(region, REGION_ADD, null(), wl_proxy_get_version(region), 0, 0 as c_int, 0 as c_int, inner.width() as c_int, inner.height() as c_int);
            }
            wl_proxy_marshal_flags(effect, EFFECT_SET_BLUR_REGION, null(), 1, 0, region);
            if !region.is_null() {
                wl_proxy_marshal_flags(region, REGION_DESTROY, null(), wl_proxy_get_version(region), DESTROY);
            }
        }
        // it counts from the next picture on
        window.queue_draw();
    });
}
