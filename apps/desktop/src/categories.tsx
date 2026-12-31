import {
  BadgeCheck, Banknote, Bitcoin, BookUser, Car, Code, CreditCard, Database, FileText, Gift, HeartPulse, IdCard,
  KeyRound, Landmark, Mail, Server, Shield, StickyNote, Terminal, Trees, TrendingUp, User, Wifi,
  type LucideIcon,
} from 'lucide-react';
import type { Category } from './types';
import { useSiteIcon } from './siteIcons';

export const CATEGORIES: { id: Category; icon: LucideIcon; color: string }[] = [
  { id: 'login', icon: KeyRound, color: '#0a84ff' },
  { id: 'secure_note', icon: StickyNote, color: '#f0b400' },
  { id: 'credit_card', icon: CreditCard, color: '#5b6b85' },
  { id: 'identity', icon: User, color: '#14a8a0' },
  { id: 'passport', icon: BookUser, color: '#5856d6' },
  { id: 'driver_license', icon: Car, color: '#f27b13' },
  { id: 'ssh_key', icon: Terminal, color: '#4f5866' },
  { id: 'api_credential', icon: Code, color: '#a057d8' },
  { id: 'crypto_wallet', icon: Bitcoin, color: '#f2a400' },
  { id: 'email_account', icon: Mail, color: '#ef4563' },
  { id: 'software_license', icon: BadgeCheck, color: '#2f80ed' },
  { id: 'membership', icon: IdCard, color: '#10a9cc' },
  { id: 'wifi', icon: Wifi, color: '#30b357' },
  { id: 'server', icon: Server, color: '#3d4450' },
  { id: 'database', icon: Database, color: '#5257d6' },
  { id: 'medical_record', icon: HeartPulse, color: '#ec4f86' },
  { id: 'insurance', icon: Shield, color: '#17a596' },
  { id: 'investment_account', icon: TrendingUp, color: '#13a476' },
  { id: 'reward_program', icon: Gift, color: '#ee9d00' },
  { id: 'social_security', icon: Landmark, color: '#dc3d34' },
  { id: 'outdoor_license', icon: Trees, color: '#3fa14a' },
  { id: 'document', icon: FileText, color: '#2f80ed' },
  { id: 'bank_account', icon: Banknote, color: '#c08a12' },
];

export function categoryMeta(c: Category) {
  return CATEGORIES.find((x) => x.id === c) ?? CATEGORIES[0];
}

/** Soft top-to-bottom gradient, like an app icon. */
export const squircle = (color: string) =>
  `linear-gradient(180deg, color-mix(in srgb, ${color} 72%, #fff) 0%, ${color} 100%)`;

const PALETTE = ['#0a84ff', '#5e5ce6', '#bf5af2', '#ff375f', '#ff6b35', '#f5a700', '#30b357', '#12a8a0', '#0fa3d6', '#64748b'];

/** Stable color from a string (so an item keeps its color across sessions). */
export function colorFor(s: string) {
  let h = 0;
  for (const ch of s.toLowerCase()) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  return PALETTE[h % PALETTE.length];
}

type Size = 'sm' | 'md' | 'lg';
const ICON_PX: Record<Size, number> = { sm: 12, md: 18, lg: 30 };

export function CategoryIcon({ category, size = 'md' }: { category: Category; size?: Size }) {
  const { icon: Icon, color } = categoryMeta(category);
  return (
    <div className={`cat-icon ${size === 'md' ? '' : size}`} style={{ background: squircle(color) }}>
      <Icon size={ICON_PX[size]} strokeWidth={2.1} />
    </div>
  );
}

/**
 * Logins get a monogram (first letter of the site/title) in a stable color: no
 * favicons are fetched, so nothing about your accounts ever leaves the device.
 */
export function ItemIcon({ category, title, url, size = 'md' }: { category: Category; title: string; url?: string; size?: Size }) {
  const letter = [...title.trim()][0]?.toUpperCase();
  const icon = useSiteIcon(category === 'login' ? url : undefined);
  if (icon) {
    return (
      <div className={`cat-icon site ${size === 'md' ? '' : size}`}>
        <img src={icon} alt="" draggable={false} />
      </div>
    );
  }
  if (category !== 'login' || !letter || !/\p{L}|\p{N}/u.test(letter)) return <CategoryIcon category={category} size={size} />;
  return (
    <div className={`cat-icon ${size === 'md' ? '' : size}`} style={{ background: squircle(colorFor(title.trim())) }}>
      {letter}
    </div>
  );
}

export function VaultAvatar({ name }: { name: string }) {
  return (
    <span className="vault-avatar" style={{ background: squircle(colorFor(name)) }}>{[...name.trim()][0]?.toUpperCase() ?? '•'}</span>
  );
}
