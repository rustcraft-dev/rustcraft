// Pages under /<code>/ are served by the route of the page in English (@rustcraft/ui/i18n/hooks.ts).
import { rerouteLang } from '@rustcraft/ui/i18n/hooks.ts';

export const reroute = rerouteLang('account', '/account');
