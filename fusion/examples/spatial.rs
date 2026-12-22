use glam::Quat;
use gluon_ipc::Liveness;
use stardust_xr_fusion::{
	client::Client,
	drawable::ModelExt,
	project_local_resources,
	spatial::{Spatial, SpatialExt, Transform},
	types::rgba_linear,
};
use stardust_xr_protocol::{
	model::{MaterialParameter, Model},
	types::Resource,
};
use tokio::sync::broadcast::error::RecvError;
use tracing::warn;

#[tokio::main(flavor = "current_thread")]
async fn main() {
	tracing_subscriber::fmt::init();
	let (client, root) = Client::connect(&[&project_local_resources!("res")])
		.await
		.unwrap();
	let root_ref = root.spatial_ref().await.unwrap();

	let (gyro_spatial, gyro_spatial_ref) = Spatial::new(&client, &root_ref, Transform::IDENTITY)
		.await
		.unwrap();
	let gyro = Model::new(
		&client,
		&gyro_spatial,
		Resource::Namespaced {
			namespace: "fusion".into(),
			path: "gyro".into(),
		},
	)
	.await
	.unwrap();

	let gem = gyro.get_part("Gem").await.unwrap().unwrap();
	let gem_spatial = gem.get_spatial().await.unwrap();
	let ring_inner = gyro
		.get_part("OuterRing/MiddleRing/InnerRing")
		.await
		.unwrap()
		.unwrap();
	let ring_inner_spatial = ring_inner.get_spatial().await.unwrap();
	let ring_middle = gyro
		.get_part("OuterRing/MiddleRing")
		.await
		.unwrap()
		.unwrap();
	let ring_middle_spatial = ring_middle.get_spatial().await.unwrap();
	let ring_outer = gyro.get_part("OuterRing").await.unwrap().unwrap();
	let ring_outer_spatial = ring_outer.get_spatial().await.unwrap();

	let mut elapsed = 0f32;
	let server = client.server();
	let mut frame_recv = client.frame_receiver();
	loop {
		let frame_info = tokio::select! {
			e = frame_recv.recv() => {
				e
			}
			_ = server.death_notification() => {
				break;
			}
		};

		let info = match frame_info {
			Ok(v) => v,
			Err(RecvError::Lagged(n)) => {
				warn!("lost {n} frame events");
				continue;
			}
			Err(RecvError::Closed) => {
				break;
			}
		};
		elapsed += info.delta;

		gem.set_material_parameter(
			"color",
			MaterialParameter::Color {
				value: rgba_linear!(0.0, 0.25, 1.0, elapsed.sin().abs()),
			},
		)
		.await
		.unwrap();
		use stardust_xr_fusion::spatial::PartialTransform as PartTransform;
		gem_spatial
			.set_transform(
				gyro_spatial_ref.clone(),
				PartTransform::from_rotation(Quat::from_rotation_y(elapsed)),
			)
			.unwrap();
		ring_inner_spatial
			.set_transform(
				ring_middle_spatial.spatial_ref().await.unwrap(),
				PartTransform::from_rotation(Quat::from_rotation_x(elapsed)),
			)
			.unwrap();
		ring_middle_spatial
			.set_transform(
				ring_outer_spatial.spatial_ref().await.unwrap(),
				PartTransform::from_rotation(Quat::from_rotation_z(elapsed)),
			)
			.unwrap();
		ring_outer_spatial
			.set_transform(
				gyro_spatial_ref.clone(),
				PartTransform::from_rotation(Quat::from_rotation_x(elapsed)),
			)
			.unwrap();
	}
}
