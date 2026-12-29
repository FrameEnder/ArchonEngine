-- The Cu Sith Gourd (item 49805) was used up and taught nothing until 2026-12-29: the characters made before `beasts` was
-- added had no room in it. Who has done Strangers in the Wood (5490, byte 686, bit 0x20), which gives the gourd, has none
-- left and no beasts gets the Cu Sith (the first bit.)
UPDATE `unlock` SET `beasts` = '[1]' WHERE `beasts` = '[]'
    AND `content_id` IN (SELECT `content_id` FROM `quest` WHERE (json_extract(`completed`, '$[686]') & 32) <> 0)
    AND `content_id` NOT IN (SELECT `content_id` FROM `inventory` WHERE `contents` LIKE '%49805%');
