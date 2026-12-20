export function valleyDepths(sites) {
  return sites.map(({ elevation, neighbors }) => {
    const [n, e, s, w] = neighbors.map(([id]) => sites[id].elevation - elevation)
    return Math.max(Math.min(n, s), Math.min(e, w))
  })
}

export function inhabitedValleys(terrain, depth, counts) {
  const rank = (i) =>
    depth[i] + (terrain.sites[i].elevation >= terrain.water ? 90 : 0) + (counts[i][0] > 0 ? 35 : 0)
  return terrain.sites
    .map((_, i) => i)
    .filter((i) => depth[i] > 0 && counts[i][1] > 0)
    .sort((a, b) => rank(b) - rank(a) || a - b)
    .slice(0, 4)
}
