CREATE TABLE public.games (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    revision BIGINT NOT NULL DEFAULT 0 CHECK (revision >= 0),
    state JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE public.games ENABLE ROW LEVEL SECURITY;

REVOKE ALL ON TABLE public.games
    FROM PUBLIC, anon, authenticated;

CREATE FUNCTION public.game_changed()
RETURNS TRIGGER
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at = NOW();

    RETURN NEW;
END;
$$;

CREATE TRIGGER on_game_changed
    BEFORE UPDATE ON public.games
    FOR EACH ROW
    EXECUTE FUNCTION public.game_changed();