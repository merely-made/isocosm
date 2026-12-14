// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

import { strict as assert } from 'node:assert'
import { test } from 'node:test'
import { valleyDepths, inhabitedValleys } from './valleys.js'

test('opposing slopes count, adjacent slopes alone do not', () => {
  const neighbors = [[0], [1], [2], [3]]
  const sites = [8, 7, 4, 1, 2].map((elevation) => ({ elevation, neighbors }))
  assert.equal(valleyDepths(sites)[4], 2)
  sites[2].elevation = 2
  assert.equal(valleyDepths(sites)[4], 0)
})

test('the four choices follow current residents, dry land, food and stable site order', () => {
  const sites = [1, 0, 2, 1, 1, 1, 1].map((elevation) => ({ elevation }))
  const terrain = { sites, water: 1 }
  const depth = [2, 4, 3, 3, 1, 0, 100]
  const counts = [[0, 1], [1, 1], [0, 1], [0, 1], [1, 1], [1, 1], [1, 0]]
  assert.deepEqual(inhabitedValleys(terrain, depth, counts), [4, 2, 3, 0])
  counts[4][1] = 0
  assert.deepEqual(inhabitedValleys(terrain, depth, counts), [2, 3, 0, 1])
})
