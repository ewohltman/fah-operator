//! Generates the CustomResourceDefinition YAML for the `FoldingAtHome` resource.
//!
//! Run with `cargo run --bin crdgen > deploy/crd.yaml`.

use fah_operator::crd::FoldingAtHome;
use kube::CustomResourceExt;

fn main() {
    let mut crd = FoldingAtHome::crd();
    // kube emits `categories: []`, which the API server drops, so ArgoCD would
    // see permanent drift and re-apply the CRD forever.
    crd.spec.names.categories = None;
    print!(
        "{}",
        serde_yaml::to_string(&crd).expect("serialize CRD to YAML")
    );
}
