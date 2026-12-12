export interface InfoplaneEntry {
  id: number;
  label: string;
  short: string;
  category: 'Player & World' | 'Creatures' | 'Items & Keys' | 'Platforms & Doors' | 'Markers';
  color: string;
  notes?: string;
}

export const INFOPLANE_CATALOG: readonly InfoplaneEntry[] = [
  { id: 0, label: 'Empty / None', short: 'CLR', category: 'Markers', color: '#64748b' },
  { id: 1, label: 'Keen Spawn (Facing Right)', short: 'K>', category: 'Player & World', color: '#55FFFF' },
  { id: 2, label: 'Keen Spawn (Facing Left)', short: '<K', category: 'Player & World', color: '#55FFFF' },
  { id: 3, label: 'World Map Keen Spawn', short: 'WM', category: 'Player & World', color: '#55FFFF' },
  { id: 4, label: 'Poison Slug', short: 'SLG', category: 'Creatures', color: '#55FF55' },
  { id: 5, label: 'Mad Mushroom', short: 'MSH', category: 'Creatures', color: '#FF5555' },
  { id: 6, label: 'Poison Slug (Alt / Easy)', short: 'SL2', category: 'Creatures', color: '#55FF55' },
  { id: 7, label: 'Wormouth', short: 'WRM', category: 'Creatures', color: '#FFFF55' },
  { id: 8, label: 'Arachnut', short: 'ARA', category: 'Creatures', color: '#FF55FF' },
  { id: 9, label: 'Skypest', short: 'SKY', category: 'Creatures', color: '#55FFFF' },
  { id: 10, label: 'Inchworm', short: 'INC', category: 'Creatures', color: '#55FF55' },
  { id: 11, label: 'Bounder', short: 'BND', category: 'Creatures', color: '#FF5555' },
  { id: 12, label: 'Lick (Blue Fire)', short: 'LCK', category: 'Creatures', color: '#5555FF' },
  { id: 13, label: 'Mimrock', short: 'MIM', category: 'Creatures', color: '#AA5500' },
  { id: 14, label: 'Berkeloid', short: 'BRK', category: 'Creatures', color: '#FF5555' },
  { id: 15, label: 'Dopefish', short: 'DFP', category: 'Creatures', color: '#55FF55' },
  { id: 16, label: 'Schoolfish / Bubble', short: 'FSH', category: 'Creatures', color: '#55FFFF' },
  { id: 17, label: 'Sprite / Scuba / Foot', short: 'SP1', category: 'Player & World', color: '#FFFF55' },
  { id: 18, label: 'Council Member / Oracle', short: 'CNC', category: 'Player & World', color: '#FFFF55' },
  { id: 19, label: 'Miragia / Underwater Mine', short: 'MIN', category: 'Creatures', color: '#FF5555' },
  { id: 20, label: 'Princess Lindsey / Hint', short: 'LND', category: 'Player & World', color: '#FF55FF' },
  { id: 21, label: 'Dart Shooter Up', short: 'D^', category: 'Creatures', color: '#FF5555' },
  { id: 22, label: 'Dart Shooter Right', short: 'D>', category: 'Creatures', color: '#FF5555' },
  { id: 23, label: 'Dart Shooter Down', short: 'Dv', category: 'Creatures', color: '#FF5555' },
  { id: 24, label: 'Dart Shooter Left', short: '<D', category: 'Creatures', color: '#FF5555' },
  { id: 25, label: 'Platform / Egg Trigger', short: 'PLT', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 27, label: 'Moving Platform (Up)', short: 'P^', category: 'Platforms & Doors', color: '#55FFFF' },
  { id: 28, label: 'Moving Platform (Right)', short: 'P>', category: 'Platforms & Doors', color: '#55FFFF' },
  { id: 29, label: 'Moving Platform (Down)', short: 'Pv', category: 'Platforms & Doors', color: '#55FFFF' },
  { id: 30, label: 'Moving Platform (Left)', short: '<P', category: 'Platforms & Doors', color: '#55FFFF' },
  { id: 31, label: 'Blocking Sprite Barrier (B)', short: 'BLK', category: 'Markers', color: '#FF55FF', notes: 'Prevents monsters/platforms from passing' },
  { id: 32, label: 'Dropping / Falling Platform', short: 'DRP', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 33, label: 'Treasure Eater (Smirky)', short: 'SMK', category: 'Creatures', color: '#FF55FF' },
  { id: 34, label: 'Blue Bird', short: 'BRD', category: 'Creatures', color: '#5555FF' },
  { id: 43, label: 'Platform Arrow Up / Nudge', short: '^', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 44, label: 'Platform Arrow Right', short: '>', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 45, label: 'Platform Arrow Down', short: 'v', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 46, label: 'Platform Arrow Left', short: '<', category: 'Platforms & Doors', color: '#FFFF55' },
  { id: 47, label: 'Red Keygem', short: 'RKY', category: 'Items & Keys', color: '#FF5555' },
  { id: 48, label: 'Yellow Keygem', short: 'YKY', category: 'Items & Keys', color: '#FFFF55' },
  { id: 49, label: 'Blue Keygem', short: 'BKY', category: 'Items & Keys', color: '#5555FF' },
  { id: 50, label: 'Green Keygem', short: 'GKY', category: 'Items & Keys', color: '#55FF55' },
  { id: 55, label: 'Bonus Points / Candy', short: 'PTS', category: 'Items & Keys', color: '#55FFFF' },
  { id: 61, label: '100 pts (Shikadi Soda)', short: '100', category: 'Items & Keys', color: '#55FF55' },
  { id: 62, label: '200 pts (Three-Tooth Gum)', short: '200', category: 'Items & Keys', color: '#55FFFF' },
  { id: 63, label: '500 pts (Shocker Choco)', short: '500', category: 'Items & Keys', color: '#AA5500' },
  { id: 64, label: '1000 pts (Jawbreaker)', short: '1K', category: 'Items & Keys', color: '#FF5555' },
  { id: 65, label: '2000 pts (Doughnut)', short: '2K', category: 'Items & Keys', color: '#FFFF55' },
  { id: 66, label: '5000 pts (Ice Cream)', short: '5K', category: 'Items & Keys', color: '#FF55FF' },
  { id: 67, label: 'Raindrop / Lifewater Flask', short: '1UP', category: 'Items & Keys', color: '#55FFFF' },
  { id: 68, label: 'Neural Stunner Ammo', short: 'AMO', category: 'Items & Keys', color: '#FFFF55' },
  { id: 71, label: 'Wetsuit / Key Item', short: 'WET', category: 'Items & Keys', color: '#55FFFF' },
  { id: 74, label: 'Extra Hard Monster Spawn', short: 'HRD', category: 'Creatures', color: '#FF5555' },
  { id: 81, label: 'Secret / Hint / Bridge Marker', short: 'SEC', category: 'Markers', color: '#FF55FF' },
];

export const INFOPLANE_BY_ID = new Map<number, InfoplaneEntry>(
  INFOPLANE_CATALOG.map((e) => [e.id, e]),
);

export function formatInfoplaneLabel(val: number): string {
  if (val === 0) return '0';
  const entry = INFOPLANE_BY_ID.get(val);
  if (entry) return entry.short;
  if (val > 0xff) {
    const tx = (val >> 8) & 0xff;
    const ty = val & 0xff;
    return `${tx},${ty}`;
  }
  return String(val);
}
