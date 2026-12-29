// Platform logos from Simple Icons (CC0). Rendered with fill=currentColor.
export const icons = {
    Twitch: `<svg viewBox="0 0 24 24" fill="currentColor"><path d="M11.571 4.714h1.715v5.143H11.57zm4.715 0H18v5.143h-1.714zM6 0L1.714 4.286v15.428h5.143V24l4.286-4.286h3.428L22.286 12V0zm14.571 11.143l-3.428 3.428h-3.429l-3 3v-3H6.857V1.714h13.714Z"/></svg>`,
    YouTube: `<svg viewBox="0 0 24 24" fill="currentColor"><path d="M23.498 6.186a3.016 3.016 0 0 0-2.122-2.136C19.505 3.545 12 3.545 12 3.545s-7.505 0-9.377.505A3.017 3.017 0 0 0 .502 6.186C0 8.07 0 12 0 12s0 3.93.502 5.814a3.016 3.016 0 0 0 2.122 2.136c1.871.505 9.376.505 9.376.505s7.505 0 9.377-.505a3.015 3.015 0 0 0 2.122-2.136C24 15.93 24 12 24 12s0-3.93-.502-5.814zM9.545 15.568V8.432L15.818 12l-6.273 3.568z"/></svg>`,
    Kick: `<svg viewBox="0 0 24 24" fill="currentColor"><path d="M1.333 0h8v5.333H12V2.667h2.667V0h8v8H20v2.667h-2.667v2.666H20V16h2.667v8h-8v-2.667H12v-2.666H9.333V24h-8Z"/></svg>`,
    TikTok: `<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12.525.02c1.31-.02 2.61-.01 3.91-.02.08 1.53.63 3.09 1.75 4.17 1.12 1.11 2.7 1.62 4.24 1.79v4.03c-1.44-.05-2.89-.35-4.2-.97-.57-.26-1.1-.59-1.62-.93-.01 2.92.01 5.84-.02 8.75-.08 1.4-.54 2.79-1.35 3.94-1.31 1.92-3.58 3.17-5.91 3.21-1.43.08-2.86-.31-4.08-1.03-2.02-1.19-3.44-3.37-3.65-5.71-.02-.5-.03-1-.01-1.49.18-1.9 1.12-3.72 2.58-4.96 1.66-1.44 3.98-2.13 6.15-1.72.02 1.48-.04 2.96-.04 4.44-.99-.32-2.15-.23-3.02.37-.63.41-1.11 1.04-1.36 1.75-.21.51-.15 1.07-.14 1.61.24 1.64 1.82 3.02 3.5 2.87 1.12-.01 2.19-.66 2.77-1.61.19-.33.4-.67.41-1.06.1-1.79.06-3.57.07-5.36.01-4.03-.01-8.05.02-12.07z"/></svg>`
};

// Platform brand colors (platform logos always use these, never the chatter's color)
export const brandColors = { Twitch: '#9146FF', YouTube: '#FF0000', Kick: '#53FC18', TikTok: '#FF0050', virtual: '#0ea5e9' };

// UI icons (activity feed, toasts). Line icons in the style of Feather/Lucide (MIT/ISC).
const svgLine = (inner) => `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${inner}</svg>`;
export const uiIcons = {
    sub: svgLine('<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>'),
    resub: svgLine('<polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/>'),
    gift: svgLine('<polyline points="20 12 20 22 4 22 4 12"/><rect x="2" y="7" width="20" height="5"/><line x1="12" y1="22" x2="12" y2="7"/><path d="M12 7H7.5a2.5 2.5 0 0 1 0-5C11 2 12 7 12 7z"/><path d="M12 7h4.5a2.5 2.5 0 0 0 0-5C13 2 12 7 12 7z"/>'),
    bits: svgLine('<path d="M6 3h12l4 6-10 13L2 9Z"/><path d="M11 3 8 9l4 13 4-13-3-6"/><path d="M2 9h20"/>'),
    raid: svgLine('<path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/>'),
    follow: svgLine('<path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/>'),
    check: svgLine('<path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/>'),
    virtual: svgLine('<path d="M10 2v7.527a2 2 0 0 1-.211.896L4.72 20.55a1 1 0 0 0 .9 1.45h12.76a1 1 0 0 0 .9-1.45l-5.069-10.127A2 2 0 0 1 14 9.527V2"/><path d="M8.5 2h7"/><path d="M7 16h10"/>')
};
uiIcons.host = uiIcons.raid;
uiIcons.superchat = uiIcons.bits; // YouTube Super Chat / Super Sticker
uiIcons.member = uiIcons.sub;    // YouTube new member

// Built-in viewer badges (used when a platform doesn't provide a custom badge image).
// Each entry is [backgroundColor, svgPath(s)] rendered in a 16x16 white-on-color square.
const badgeSvg = (inner) => `<svg viewBox="0 0 16 16" fill="currentColor">${inner}</svg>`;
export const badgeIcons = {
    broadcaster: ['#e91916', badgeSvg('<path d="M2 4.5A1.5 1.5 0 0 1 3.5 3h6A1.5 1.5 0 0 1 11 4.5v1.6l2.4-1.6A.7.7 0 0 1 14.5 5v6a.7.7 0 0 1-1.1.5L11 9.9v1.6A1.5 1.5 0 0 1 9.5 13h-6A1.5 1.5 0 0 1 2 11.5z"/>')],
    moderator:   ['#00ad03', badgeSvg('<path d="M13.3 2.7 9.8 6.2 8.2 4.6 6.8 6l1.1 1.1-4.6 4.6 1 1 4.6-4.6L10 9.2l1.4-1.4-1.6-1.6 3.5-3.5z"/>')],
    vip:         ['#e005b9', badgeSvg('<path d="M4.5 2.5h7L14 6.5 8 13.5 2 6.5z"/>')],
    subscriber:  ['#8205b4', badgeSvg('<path d="M8 1.8 9.9 5.6l4.2.6-3 3 .7 4.2L8 11.4l-3.8 2 .7-4.2-3-3 4.2-.6z"/>')],
    member:      ['#107516', badgeSvg('<path d="M8 1.8 9.9 5.6l4.2.6-3 3 .7 4.2L8 11.4l-3.8 2 .7-4.2-3-3 4.2-.6z"/>')],
    founder:     ['#9146ff', badgeSvg('<path d="M3 2.5h10v11l-5-3-5 3z"/>')],
    og:          ['#00b894', badgeSvg('<path d="M2.5 11.5 4 5l4 3 4-3 1.5 6.5z"/>')],
    gifter:      ['#1f69ff', badgeSvg('<path d="M2.5 6.5h11v7h-11zm4.5 0v7m-4.5-3h11M5.5 6.5C4 6.5 3.5 4 5.2 3.5 6.5 3.1 7.6 5 8 6.5c.4-1.5 1.5-3.4 2.8-3 1.7.5 1.2 3-.3 3z"/>')],
    bits:        ['#9146ff', badgeSvg('<path d="M8 1.5 13 8l-5 6.5L3 8z"/>')],
    verified:    ['#9146ff', badgeSvg('<path d="M6.6 11.8 3.2 8.4l1.2-1.2 2.2 2.2 5-5 1.2 1.2z"/>')],
    staff:       ['#200f33', badgeSvg('<path d="M11.6 2.5a3.2 3.2 0 0 0-3.8 4.2L3 11.5l1.5 1.5 4.8-4.8a3.2 3.2 0 0 0 4.2-3.8l-1.9 1.9-1.9-1.9z"/>')],
    artist:      ['#1e69ff', badgeSvg('<path d="M11.8 2.4a1.6 1.6 0 0 1 2.2 2.2L7.5 11l-3 1 1-3z"/>')],
    turbo:       ['#6441a5', badgeSvg('<path d="M9.2 1.5 3.5 9h4.2L6.8 14.5 12.5 7H8.3z"/>')],
    prime:       ['#00a0d6', badgeSvg('<path d="M2.5 11.5 4 4.5l4 3.2 4-3.2 1.5 7z"/>')]
};
