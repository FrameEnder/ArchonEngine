-- The beasts a Beastmaster has (the XBMPet sheet's rows from 1): a bitmask.
ALTER TABLE `unlock` ADD COLUMN `beasts` TEXT NOT NULL DEFAULT '[]';
