-- Puts the game's internal passive ids back on PoB2 trees that lack them.
--
-- PoB2 v0.25.0 (the Stable engine) stores each 1.0 passive's display name
-- where the game's internal id (stringId, e.g. "lightning14") belongs. The
-- game's .build files use those ids, so .build import and "Save to game"
-- need them. tree_string_ids.lua (made from the Beta PoB2 by
-- scripts/make-tree-string-ids.py) has the right ids by node number.
--
-- Like pob_extensions.lua this only fills a gap: a node is changed only when
-- its stringId is its display name, so a PoB2 with real ids is left alone.

local M = { }

local ids
local function fixTree(tree)
	if not tree or tree.__stringIdsChecked then return 0 end
	tree.__stringIdsChecked = true
	ids = ids or require("tree_string_ids")
	local map = ids[tree.treeVersion]
	if not map then return 0 end
	local fixed = 0
	for id, node in pairs(tree.nodes or { }) do
		local want = map[id]
		if want and node.stringId ~= want and node.stringId == (node.dn or node.name) then
			node.stringId = want
			node.iname = want
			fixed = fixed + 1
		end
	end
	tree.stringIdsFixed = fixed
	return fixed
end

-- Fixes the trees PoB already loaded and any it loads later.
function M.install(main)
	for _, tree in pairs(main.tree or { }) do
		fixTree(tree)
	end
	local rawLoadTree = main.LoadTree
	main.LoadTree = function(self, treeVersion, ...)
		local tree = rawLoadTree(self, treeVersion, ...)
		fixTree(tree)
		return tree
	end
end

return M
