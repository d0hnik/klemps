ALTER TABLE public.users
    ADD COLUMN avatar_id SMALLINT NOT NULL DEFAULT 1,
    ADD CONSTRAINT users_avatar_id_valid
        CHECK (avatar_id IN (1, 2, 3, 4));