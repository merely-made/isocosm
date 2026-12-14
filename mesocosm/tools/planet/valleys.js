// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

// Depth is fixed for this terrain. Only opposite neighbors form a valley.
export function valleyDepths(sites) {
  return sites.map(({ elevation, neighbors }) => {
    const [n, e, s, w] = neighbors.map(([id]) => sites[id].elevation - elevation)
    return Math.max(Math.min(n, s), Math.min(e, w))
  })
}

// Occupancy and food are read from the displayed tick, including on rewind.
export function inhabitedValleys(terrain, depth, counts) {
  const rank = (i) =>
    depth[i] + (terrain.sites[i].elevation >= terrain.water ? 90 : 0) + (counts[i][0] > 0 ? 35 : 0)
  return terrain.sites
    .map((_, i) => i)
    .filter((i) => depth[i] > 0 && counts[i][1] > 0)
    .sort((a, b) => rank(b) - rank(a) || a - b)
    .slice(0, 4)
}
