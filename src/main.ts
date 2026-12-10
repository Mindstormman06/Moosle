import { Actions } from "./actions";
import { Store } from "./store";
import { DashboardView } from "./views/dashboard-view";
import { LoginView } from "./views/login-view";

const store = new Store();
const actions = new Actions(store);
new LoginView(store, actions);
new DashboardView(store, actions);
void actions.boot();
