CREATE TABLE public.game_members (
    game_id UUID REFERENCES public.games(id) ON DELETE CASCADE,
    user_id UUID REFERENCES public.users(id) ON DELETE CASCADE,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (game_id, user_id)
);

CREATE INDEX game_members_user_id_idx
    ON public.game_members (user_id);

ALTER TABLE public.game_members ENABLE ROW LEVEL SECURITY;

REVOKE ALL ON TABLE public.game_members
    FROM PUBLIC, anon, authenticated;