// Every icon of the app, by the name the code uses (Lucide, ISC license).
import {
  ArrowUpDown, AtSign, Badge, Bell, BellOff, BellRing, Briefcase, Building, Building2, Cake, Calendar, CalendarClock, CaseSensitive, Check, ChevronDown, ChevronRight, CircleHelp, ClipboardPaste, ClipboardType, Clock, Cloud, CloudAlert,
  CloudOff, Contrast, Copy, CopyPlus, Crop, Download, Ellipsis, ExternalLink, Eye, FileText, FlaskConical, Folder, Gift, Globe, Hand, Hash, Heart, History, Image, ImagePlus, Info, Key, Keyboard, Languages, Layers, Link, List, ListFilter,
  ListPlus, LogOut, Mail, Map as MapIcon, MapPin, Maximize, Maximize2, Menu, Merge, MessageCircle, MessageSquare, Minimize2, Minus, Monitor, Moon, NotebookPen, Palette, PanelLeft, PanelLeftClose, PanelLeftOpen, Pencil, Phone, PhoneOff, Plus,
  QrCode, Redo2, RefreshCw, RotateCcw, Rows3, Save, Scaling, Scissors, Search, Send, Settings, ShieldCheck, SlidersHorizontal, Smile, Sparkles, Speech, SquarePlus, Star, StretchHorizontal, Sun, SwatchBook, Tag, Tags, TextSelect,
  Trash2, TriangleAlert, Type, Undo2, Unlink, Upload, User, UserCheck, UserPlus, UserRound, Users, UsersRound, WandSparkles, X,
} from 'lucide-vue-next';

export const ICONS = {
  'arrow-up-down': ArrowUpDown, 'at-sign': AtSign, badge: Badge, bell: Bell, 'bell-off': BellOff, 'bell-ring': BellRing, briefcase: Briefcase, building: Building, 'building-2': Building2, cake: Cake, calendar: Calendar,
  'calendar-clock': CalendarClock, letters: CaseSensitive, check: Check, down: ChevronDown, right: ChevronRight, help: CircleHelp, paste: ClipboardPaste, 'from-text': ClipboardType, clock: Clock, cloud: Cloud, 'cloud-alert': CloudAlert,
  'cloud-off': CloudOff, contrast: Contrast, copy: Copy, duplicate: CopyPlus, crop: Crop, download: Download, more: Ellipsis, external: ExternalLink, eye: Eye, file: FileText, test: FlaskConical, folder: Folder, gift: Gift, globe: Globe,
  hand: Hand, hash: Hash, heart: Heart, history: History, image: Image, 'image-plus': ImagePlus, info: Info, key: Key, keyboard: Keyboard, languages: Languages, layers: Layers, link: Link, list: List, filter: ListFilter, 'list-plus': ListPlus,
  quit: LogOut, mail: Mail, map: MapIcon, 'map-pin': MapPin, full: Maximize, large: Maximize2, menu: Menu, merge: Merge, 'message-circle': MessageCircle, 'message-square': MessageSquare, unfull: Minimize2, minus: Minus, monitor: Monitor, moon: Moon,
  'notebook-pen': NotebookPen, palette: Palette, side: PanelLeft, 'side-close': PanelLeftClose, 'side-open': PanelLeftOpen, pencil: Pencil, phone: Phone, 'phone-off': PhoneOff, plus: Plus, qr: QrCode, redo: Redo2, sync: RefreshCw,
  reset: RotateCcw, rows: Rows3, save: Save, scale: Scaling, scissors: Scissors, search: Search, send: Send, settings: Settings, shield: ShieldCheck, sliders: SlidersHorizontal, smile: Smile, sparkles: Sparkles, speech: Speech,
  'plus-square': SquarePlus, star: Star, stripes: StretchHorizontal, sun: Sun, swatch: SwatchBook, tag: Tag, tags: Tags, 'select-all': TextSelect, trash: Trash2, warn: TriangleAlert, type: Type, undo: Undo2, unlink: Unlink,
  upload: Upload, user: User, 'user-check': UserCheck, 'user-plus': UserPlus, 'user-round': UserRound, users: Users, 'users-round': UsersRound, wand: WandSparkles, x: X,
};

// Fixed colors of the sidebar and of signs, whatever the accent
export const COLORS = { blue: '#3b7ddd', yellow: '#d99a1c', violet: '#8b5cd6', green: '#2f9e5b', orange: '#d9722b', red: '#d64f4f', teal: '#0e9aa7', pink: '#cc4f8f', indigo: '#4b6fd6', sky: '#1f8fc4', slate: '#6b7785' };
export const tint = (c) => (COLORS[c] ? `color-mix(in srgb, ${COLORS[c]}, #fff var(--brighter))` : c);
