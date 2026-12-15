/* Boot: run every module initialiser, then decide login vs dashboard. */
if (token && user) {
      MDAdmin.run();
      showDashboard();
    } else {
      showLogin();
      // Fleet single sign-on (kanban t_c0c153f8): signed in once on mcontrol.fyi already?
      // The shell (core.js) already started the exchange and holds every API fetch until it
      // settles — wait for it here, then initialise the modules so their first fetches carry
      // the minted console token instead of 401ing at boot.
      (window.mdSsoExchange ? window.mdSsoExchange() : trySsoLogin()).then(function (ok) {
        if (!ok) return;
        MDAdmin.run();
        showDashboard();
      });
    }
