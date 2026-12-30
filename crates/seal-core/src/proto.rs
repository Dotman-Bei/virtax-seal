pub mod hosted {
    tonic::include_proto!("virtax.cluster");
    pub use hosted_client::HostedClient;
    pub use hosted_server::{Hosted, HostedServer};
}

pub mod guest {
    tonic::include_proto!("virtax.init");
    pub use guest_client::GuestClient;
    pub use guest_server::{Guest, GuestServer};
}

pub mod agent {
    tonic::include_proto!("seal.guest.v1");
    pub use agent_client::AgentClient;
    pub use agent_server::{Agent, AgentServer};
}
