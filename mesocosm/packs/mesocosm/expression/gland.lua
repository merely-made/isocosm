local GLAND = "mesocosm:secrete"

local function appetite(entropy)
    return 4 + (entropy[1] % 2)
end

function express(request, entropy)
    local granted = false
    for _, id in ipairs(request.candidates) do
        if id == GLAND then
            granted = true
        end
    end
    if not granted then
        return { tracts = {} }
    end

    local wants = nil
    for _, definition in ipairs(request.definitions) do
        if definition.id == GLAND then
            wants = definition.expressed_by[1]
        end
    end
    if wants == nil then
        return { tracts = {} }
    end

    local target = nil
    for _, part in ipairs(request.parts) do
        if target == nil and part.role == wants then
            target = part
        end
    end
    if target == nil then
        return { tracts = {} }
    end

    local ground = request.conditions.ground_mg or 0
    local cells = appetite(entropy)
    if ground < target.cell_mg * cells then
        cells = 1
    end
    if cells > target.cells then
        cells = target.cells
    end

    return {
        tracts = {
            { part = target.part, process = GLAND, cells = cells },
        },
    }
end
