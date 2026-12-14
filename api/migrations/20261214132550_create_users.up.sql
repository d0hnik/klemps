CREATE TABLE public.users (
    id UUID PRIMARY KEY REFERENCES auth.users(id) ON DELETE CASCADE,
    username TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT users_username_format
        CHECK (username ~ '^[A-Za-z0-9_]{3,32}$')
);

CREATE UNIQUE INDEX users_username_unique
    ON public.users (LOWER(username));

CREATE SEQUENCE public.user_username_seq;

ALTER TABLE public.users ENABLE ROW LEVEL SECURITY;

REVOKE ALL ON TABLE public.users
    FROM PUBLIC, anon, authenticated;

REVOKE ALL ON SEQUENCE public.user_username_seq
    FROM PUBLIC, anon, authenticated;

CREATE FUNCTION public.handle_new_user()
RETURNS TRIGGER
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = ''
AS $$
BEGIN
    LOOP
        INSERT INTO public.users (id, username)
        VALUES (
            NEW.id,
            CASE
                WHEN NEW.is_anonymous THEN 'Guest_'
                ELSE 'Player_'
            END || nextval('public.user_username_seq'::regclass)
        )
        ON CONFLICT (LOWER(username)) DO NOTHING;

        EXIT WHEN FOUND;
    END LOOP;

    RETURN NEW;
END;
$$;

REVOKE EXECUTE ON FUNCTION public.handle_new_user()
    FROM PUBLIC, anon, authenticated;

CREATE TRIGGER on_auth_user_created
    AFTER INSERT ON auth.users
    FOR EACH ROW
    EXECUTE FUNCTION public.handle_new_user();