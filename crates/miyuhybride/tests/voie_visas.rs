//! @id     miyuhybride_tests_voie_visas
//! @do     tester_voie_du_guichet_des_visas
//! @role   test
//! @layer  toolkit
//! @human  miyuhybride — voie des visas : désactivée par défaut, demande et réponse par le traité, session close périmée, motifs de refus stables (EX-48, INV-H6).

use std::collections::BTreeSet;
use std::sync::Arc;

use miyuhybride::*;
use miyuportail::sas::{decoder_reponse, traiter_requete, ResultatTrame};
use miyuportail::{
    DecodeurIsole, ErreurSas, PortailInterne, RefusParDefaut, RegistreMemoire, RequeteSas,
};

const T0: u64 = 1_800_000_000;

/// Sas en processus (même cœur que `portail-sas`, sans confinement).
struct SasEnProcessus;

impl DecodeurIsole for SasEnProcessus {
    fn decoder_lot(&self, requete: &RequeteSas) -> Result<Vec<ResultatTrame>, ErreurSas> {
        let r = traiter_requete(&requete.encoder().map_err(|_| ErreurSas::Reponse)?)
            .map_err(|_| ErreurSas::FinAnormale)?;
        decoder_reponse(&r, requete.trames.len())
    }
}

fn voie() -> VoieVisas {
    let portail = Arc::new(PortailInterne::new(
        Box::new(SasEnProcessus),
        Box::new(RefusParDefaut),
        Arc::new(RegistreMemoire::new()),
    ));
    VoieVisas::installer(portail).unwrap()
}

fn demande() -> DemandeVisaGuichet {
    DemandeVisaGuichet {
        passeport: vec![1; 300],
        delegation_passeport: Some(vec![7; 100]),
        cle_appareil: vec![2; 32],
        audience: "jayrdv".into(),
        portees: portees_texte(&["reserver", "lire"]),
        duree_secs: 900,
        emise_le: T0,
        defi: vec![3; 32],
        preuve: vec![4; 64],
    }
}

#[test]
fn voie_desactivee_jusqu_a_activation_explicite() {
    let v = voie();
    assert_eq!(v.etat().unwrap(), EtatVoie::Desactivee);
    assert_eq!(
        v.ouvrir_session().unwrap_err(),
        ErreurHybride::Portail(ErreurPortail::VoieDesactivee)
    );
    v.activer().unwrap();
    let facade = v.ouvrir_session().unwrap();
    assert_eq!(facade.etat().unwrap(), EtatVoie::Active);
}

#[test]
fn demandes_et_reponses_traversent_la_voie() {
    let v = voie();
    v.activer().unwrap();
    let facade = v.ouvrir_session().unwrap();
    let moteur = v.guichet_moteur();
    assert!(facade.lire_reponses(4).unwrap().is_empty());

    let e1 = facade.deposer(&demande(), T0).unwrap();
    let e2 = facade.deposer(&demande(), T0).unwrap();
    assert_ne!(e1, e2, "séquence comprise dans l'empreinte");
    let mut lot = moteur.relever(8).unwrap().into_iter();
    let emise = lot.next().unwrap().unwrap();
    let refusee = lot.next().unwrap().unwrap();
    assert!(lot.next().is_none());
    assert_eq!(emise.message::<DemandeVisaGuichet>().unwrap(), demande());
    assert_eq!(emise.jeton.empreinte(), &e1);

    let visa = VisaEmis {
        demande: e1.to_vec(),
        visa: vec![5; 200],
        delegation: vec![6; 100],
        pas_apres: T0 + 900,
    };
    let refus = VisaRefuse {
        demande: e2.to_vec(),
        motif: MotifRefusVisa::Perimee as u64,
    };
    moteur
        .repondre(emise.jeton, &[MessageSortant::de(&visa).unwrap()])
        .unwrap();
    moteur
        .repondre(refusee.jeton, &[MessageSortant::de(&refus).unwrap()])
        .unwrap();

    let reponses = facade.lire_reponses(8).unwrap();
    assert_eq!(
        reponses,
        [ReponseVisas::Emis(visa), ReponseVisas::Refuse(refus)]
    );
    assert_eq!(reponses[0].demande(), e1);
    assert_eq!(reponses[1].demande(), e2);
}

#[test]
fn reponse_a_une_session_close_refusee() {
    let v = voie();
    v.activer().unwrap();
    let facade = v.ouvrir_session().unwrap();
    let e = facade.deposer(&demande(), T0).unwrap();
    let moteur = v.guichet_moteur();
    let admise = moteur.relever(1).unwrap().pop().unwrap().unwrap();
    v.fermer_session().unwrap();
    let refus = MessageSortant::de(&VisaRefuse {
        demande: e.to_vec(),
        motif: MotifRefusVisa::Indisponible as u64,
    })
    .unwrap();
    assert_eq!(
        moteur.repondre(admise.jeton, &[refus]),
        Err(ErreurHybride::SessionPerimee)
    );
}

#[test]
fn motifs_de_refus_stables_et_distincts() {
    let motifs: Vec<MotifRefusVisa> = (0..=20).filter_map(MotifRefusVisa::depuis_code).collect();
    assert_eq!(motifs.len(), 12);
    for (code, motif) in (1_u64..).zip(&motifs) {
        assert_eq!(*motif as u64, code);
    }
    let textes: BTreeSet<&str> = motifs.iter().map(|m| m.texte()).collect();
    assert_eq!(textes.len(), motifs.len(), "un texte par motif");
}
