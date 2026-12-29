-- The beasts on the Beastmaster's three Battlehorns (the XBMPet sheet's rows, 0 for none), a byte each.
ALTER TABLE `unlock` ADD COLUMN `battlehorns` TEXT NOT NULL DEFAULT '[]';
