//<project
//	xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd"
//>
//	<modelVersion>4.0.0</modelVersion>
//	<groupId>com.github.chocohead</groupId>
//	<artifactId>rift</artifactId>
//	<version>v1.0.4-77</version>
//	<name>Chocohead/Rift</name>
//	<description>
//A lightweight mod loader and API for Minecraft 1.13
//</description>
//	<url>https://github.com/Chocohead/Rift</url>
//	<inceptionYear>2018</inceptionYear>
//	<licenses>
//		<license>
//			<name>MIT License</name>
//			<url>https://api.github.com/licenses/mit</url>
//			<distribution>repo</distribution>
//		</license>
//	</licenses>
//	<developers>
//		<developer>
//			<id>Chocohead</id>
//			<name/>
//			<email/>
//		</developer>
//	</developers>
//	<scm>
//		<connection>scm:git://github.com/Chocohead/Rift.git</connection>
//		<developerConnection>scm:git://github.com/Chocohead/Rift.git</developerConnection>
//		<url>git://github.com/Chocohead/Rift.git</url>
//	</scm>
//	<dependencies>
//		<dependency>
//			<groupId>org.dimdev</groupId>
//			<artifactId>mixin</artifactId>
//			<version>0.7.11-SNAPSHOT</version>
//			<scope>runtime</scope>
//			<exclusions>
//				<exclusion>
//					<artifactId>*</artifactId>
//					<groupId>*</groupId>
//				</exclusion>
//			</exclusions>
//		</dependency>
//		<dependency>
//			<groupId>net.minecraft</groupId>
//			<artifactId>launchwrapper</artifactId>
//			<version>1.12</version>
//			<scope>runtime</scope>
//			<exclusions>
//				<exclusion>
//					<artifactId>*</artifactId>
//					<groupId>*</groupId>
//				</exclusion>
//			</exclusions>
//		</dependency>
//		<dependency>
//			<groupId>org.ow2.asm</groupId>
//			<artifactId>asm</artifactId>
//			<version>6.2</version>
//			<scope>runtime</scope>
//		</dependency>
//		<dependency>
//			<groupId>org.ow2.asm</groupId>
//			<artifactId>asm-commons</artifactId>
//			<version>6.2</version>
//			<scope>runtime</scope>
//		</dependency>
//	</dependencies>
//</project>

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
#[serde(rename_all = "camelCase")]
pub struct MavenMetadataVersioning {
	pub snapshot: Option<MavenMetadataSnapshot>,
	pub versions: Option<MavenMetadataVersions>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataVersions {
	pub version: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataSnapshot {
	pub timestamp: String,
	pub buildNumber: i32,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataRoot {
	pub versioning: MavenMetadataVersioning,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MavenPomDependency {
	pub group_id: String,
	pub artifact_id: String,
	pub version: String,
}

impl MavenPomDependency {
	pub fn coord(&self) -> String {
		format!("{}:{}:{}", self.group_id, self.artifact_id, self.version)
	}
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenPomDependencies {
	pub dependency: Vec<MavenPomDependency>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MavenPomProject {
	pub dependencies: MavenPomDependencies,
}
