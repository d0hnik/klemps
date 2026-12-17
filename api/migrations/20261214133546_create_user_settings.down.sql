DROP TRIGGER on_user_created_settings ON public.users;

DROP FUNCTION public.handle_new_user_settings();

DROP TABLE public.user_settings;