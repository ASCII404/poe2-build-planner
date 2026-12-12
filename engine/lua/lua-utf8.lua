-- Minimal pure-Lua stand-in for the native `lua-utf8` module that Path of
-- Building's desktop runtime ships as a DLL. Headless PoB only uses it for
-- number formatting (thousands separators) and text-box caret movement, so a
-- small subset is enough. Byte-based functions fall back to the string
-- library, which is correct for the ASCII separators PoB uses by default.

local M = {}

-- Iterate the UTF-8 characters of s as substrings.
local function chars(s)
	return s:gmatch("[%z\1-\127\194-\244][\128-\191]*")
end

function M.reverse(s)
	local out = {}
	for ch in chars(s) do
		table.insert(out, 1, ch)
	end
	return table.concat(out)
end

M.gsub = string.gsub
M.find = string.find
M.match = string.match
M.sub = string.sub
M.len = function(s)
	local n = 0
	for _ in chars(s) do n = n + 1 end
	return n
end

-- utf8.next(s, i, step): byte index of the next (step = 1) or previous
-- (step = -1) character start after/before byte index i, or nil.
function M.next(s, i, step)
	step = step or 1
	i = i or 0
	local function isCont(pos)
		local b = s:byte(pos)
		return b and b >= 128 and b < 192
	end
	if step >= 0 then
		local p = i + 1
		while p <= #s and isCont(p) do p = p + 1 end
		if p > #s then return nil end
		return p
	else
		local p = i - 1
		while p >= 1 and isCont(p) do p = p - 1 end
		if p < 1 then return nil end
		return p
	end
end

return M
