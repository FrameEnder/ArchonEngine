-- The secret recipe books learned (the SecretRecipeBook sheet's rows) and the framer's kits: bitmasks.
ALTER TABLE `unlock` ADD COLUMN `secret_recipe_books` TEXT NOT NULL DEFAULT '[]';
ALTER TABLE `unlock` ADD COLUMN `framers_kits` TEXT NOT NULL DEFAULT '[]';
