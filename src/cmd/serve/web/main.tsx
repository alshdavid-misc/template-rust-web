import { PreactRouter } from "@alshdavid/rx";
import { HomePage } from "./pages/home.page.tsx";

const router = new PreactRouter({
  root: document.getElementById("root"),
});

router.path("/", ({ mount }) => mount(HomePage));

router.bootstrap();
