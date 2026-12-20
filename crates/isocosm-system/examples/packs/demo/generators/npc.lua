function call_gen(request_json, entropy, request)
    local archetypes = { "goblin", "kobold", "giant-spider", "wolf" }
    local names = {
        "Skreek", "Grix", "Molt", "Vane",
        "Threep", "Korga", "Nix", "Brak"
    }
    local temper = { "wary", "greedy", "lost", "hungry" }
    local a = (entropy % #archetypes) + 1
    local n = ((entropy // 4) % #names) + 1
    local t = ((entropy // 32) % #temper) + 1
    return {
        type = "npc",
        npc = {
            key = archetypes[a],
            name = names[n],
            tags = { "wandering", temper[t] }
        }
    }
end
