DROP TRIGGER on_auth_user_created ON auth.users;

DROP FUNCTION public.handle_new_user();

DROP SEQUENCE public.user_username_seq;

DROP TABLE public.users;