import { GUIDE } from "../exam/core";
import { PAGES } from "../exam/TestDay";
import { Out } from "./kit";

export function About() {
  return (
    <details className="about">
      <summary>
        About paperbeaver <span className="small">Sources and test rules</span>
      </summary>
      <div>
        <p>
          <strong>Independent practice only.</strong> Immigration, Refugees and Citizenship Canada (IRCC) does not
          produce or endorse paperbeaver. IRCC’s <Out href={PAGES.study}>public test description</Out> inspired this
          mock. We use the published timing, question types and pass mark. We designed the screens and review tools
          ourselves.
        </p>
        <p>
          <strong>Test confidentiality.</strong> We do not copy or reconstruct any part of the real test. We do not ask
          for or use feedback from real test sessions. Sharing confidential test content here is prohibited. Never send
          questions, answers, screenshots, recordings or descriptions from memory.
        </p>
        <p>
          <strong>Before the real test, close this app.</strong> Follow your invitation and the terms you accept. IRCC’s{" "}
          <Out href={PAGES.online}>online test rules</Out> say to work alone and forbid study materials and other
          devices during the test.
        </p>
        <p>
          <strong>Copyright and official symbols.</strong> Our practice questions use public sources. Guide excerpts are
          copied from IRCC’s <Out href={`${GUIDE}.html`}>Discover Canada</Out>: The Rights and Responsibilities of
          Citizenship. We link to the sources and use no government logos, wordmark or coat of arms. The{" "}
          <Out href="https://www.canada.ca/en/transparency/terms.html">Canada.ca terms</Out> set rules for reusing
          public materials and official symbols. For reproduction rights and infringement, see the Copyright Act,{" "}
          <Out href="https://laws-lois.justice.gc.ca/eng/acts/C-42/section-3.html">section 3</Out> and{" "}
          <Out href="https://laws-lois.justice.gc.ca/eng/acts/C-42/section-27.html">section 27</Out>.
        </p>
        <p className="small">
          Use the official guide first. Read{" "}
          <Out href={`${GUIDE}/notice.html`}>IRCC’s notice about third-party study tools</Out>. This app provides no
          legal advice.
        </p>
      </div>
    </details>
  );
}
