function pickLang(request, url) {
  const q = (url.searchParams.get('lang') || '').toLowerCase();
  if (q === 'ru' || q === 'uk' || q === 'en') return q;

  const accept = (request.headers.get('Accept-Language') || '').toLowerCase();
  if (!accept) return 'en';

  const parts = accept.split(',').map((entry) => {
    const [tagPart, ...params] = entry.trim().split(';');
    const tag = (tagPart || '').trim();
    let weight = 1;
    for (const p of params) {
      const m = p.trim().match(/^q=([0-9.]+)$/);
      if (m) weight = parseFloat(m[1]) || 0;
    }
    return { tag, weight };
  }).sort((a, b) => b.weight - a.weight);

  for (const { tag } of parts) {
    if (tag.startsWith('uk')) return 'uk';
    if (tag.startsWith('ru')) return 'ru';
    if (tag.startsWith('en')) return 'en';
  }
  return 'en';
}

export async function onRequest(context) {
  const url = new URL(context.request.url);
  if (url.pathname === '/' || url.pathname === '/index.html') {
    const lang = pickLang(context.request, url);
    const assetUrl = new URL(`/${lang}/index.html`, url.origin);
    const res = await context.env.ASSETS.fetch(assetUrl);
    if (res.ok) {
      const headers = new Headers(res.headers);
      headers.set('Vary', 'Accept-Language');
      headers.set('Content-Type', 'text/html; charset=utf-8');
      return new Response(res.body, { status: res.status, headers });
    }
  }
  return context.next();
}
