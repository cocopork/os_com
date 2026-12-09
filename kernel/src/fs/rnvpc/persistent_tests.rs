// SPDX-License-Identifier: MPL-2.0

//! Behavioral regressions for the restored foreground persistent WAL.

use ostd::prelude::ktest;

use super::{
    backend::NvMemoryBackend,
    config::{NvSimMode, RnvpcConfig},
    cow::InodeCowContext,
    dram::DramNvBackend,
    frame::Rnvpc,
    layout::NvImageHeader,
    metadata_wal::MetadataWalFaultPoint,
    native_metadata::{
        NativeMetadataImage, NativeMetadataKey, NativeMetadataKind, NativeMetadataResidencyRecord,
        NativeMetadataSource,
    },
    pcache_store::PcFaultPoint,
};
use crate::prelude::*;

fn pool() -> Arc<Rnvpc> {
    let config = RnvpcConfig::from_bytes(
        Some(1200 * PAGE_SIZE),
        Some(100 * PAGE_SIZE),
        Some(1100 * PAGE_SIZE),
        Some(NvSimMode::Fast),
    )
    .unwrap()
    .unwrap();
    let backend = Arc::new(DramNvBackend::allocate_with_chunk_pages(config, 2).unwrap());
    Arc::new(Rnvpc::new(backend, config, None).unwrap())
}

#[ktest]
fn persistent_wal_1025_replays_every_repeated_key() {
    let context = InodeCowContext::create(pool(), 81, 82).unwrap();
    for sequence in 0..1024 {
        context
            .update(3, 55, |bytes| bytes[0] = sequence as u8)
            .unwrap();
    }
    assert_eq!(context.wal().pending(), 1024);
    assert_eq!(context.counters().foreground_checkpoints, 0);
    assert!(context.flush_candidates(10).is_empty());
    assert_eq!(context.complete_page(3).unwrap(), 0);
    assert_eq!(context.wal().pending(), 1024);
    context.update(4, 56, |bytes| bytes[0] = 99).unwrap();
    assert_eq!(context.wal().pending(), 1);
    assert_eq!(context.counters().records_replayed, 1024);
    assert_eq!(context.counters().foreground_checkpoints, 1);
    assert_eq!(context.flush_candidates(10).len(), 1);
    let mut bytes = [0; PAGE_SIZE];
    assert!(context.read_page(3, &mut bytes).unwrap());
    assert_eq!(bytes[0], 255);
}

#[ktest]
fn persistent_wal_failed_checkpoint_keeps_full_log() {
    let context = InodeCowContext::create(pool(), 83, 84).unwrap();
    for sequence in 0..1024 {
        context
            .update(3, 55, |bytes| bytes[0] = sequence as u8)
            .unwrap();
    }
    context.set_checkpoint_fault_for_test(Some(PcFaultPoint::BeforeCheckpointAnchorAdvance));
    assert!(context.update(4, 56, |_| {}).is_err());
    assert_eq!(context.wal().pending(), 1024);
    assert_eq!(context.wal().checkpointed_lsn(), 0);
    let mut bytes = [0; PAGE_SIZE];
    assert!(context.read_page(3, &mut bytes).unwrap());
    assert_eq!(bytes[0], 255);
    context.set_checkpoint_fault_for_test(None);
    context.update(4, 56, |_| {}).unwrap();
    assert_eq!(context.wal().pending(), 1);
}

#[ktest]
fn persistent_wal_flush_budget_counts_eligible_pages() {
    let context = InodeCowContext::create(pool(), 85, 86).unwrap();
    for _ in 0..1024 {
        context.update(10, 55, |_| {}).unwrap();
    }
    // The new low key is WAL-pinned, while key 10 was just checkpointed.
    context.update(0, 56, |_| {}).unwrap();
    let candidates = context.flush_candidates(1);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].0, 10);
}

#[ktest]
fn persistent_wal_finalize_reports_busy_page() {
    let pool = pool();
    let context = InodeCowContext::create(pool.clone(), 87, 88).unwrap();
    let page = pool.stage_data_page(&[0; PAGE_SIZE]).unwrap();
    let generation = pool.data_page_seq(page).unwrap();
    let pin = pool.pin_data_page(page).unwrap();
    assert!(context.finalize_flush_completion(page, generation).is_err());
    drop(pin);
    context.finalize_flush_completion(page, generation).unwrap();
}

fn restartable_pool() -> (super::dram::DramNvImage, RnvpcConfig, Arc<Rnvpc>) {
    let config = RnvpcConfig::from_bytes(
        Some(256 * PAGE_SIZE),
        Some(128 * PAGE_SIZE),
        Some(128 * PAGE_SIZE),
        Some(NvSimMode::Model),
    )
    .unwrap()
    .unwrap();
    let image = super::dram::DramNvImage::allocate_model(config).unwrap();
    let pool = Arc::new(Rnvpc::format(Arc::new(image.attach()), config, None).unwrap());
    (image, config, pool)
}

#[ktest]
fn rnvpce_old_image_version_is_rejected() {
    let (image, config, pool) = restartable_pool();
    drop(pool);
    let backend = Arc::new(image.attach());
    let mut header = NvImageHeader::default();
    backend.read_control(0, header.as_mut_bytes()).unwrap();
    header.version = 4;
    backend.write_control(0, header.as_bytes()).unwrap();
    assert!(Rnvpc::recover(backend, config, None).is_err());
}

#[ktest]
fn rnvpce_final_format_rejects_legacy_records() {
    // The final format is activated by one pool-version gate.  Reuse the
    // destructive header mutation above, then verify the final redirect wire
    // format has only the three states required by delayed allocation.
    rnvpce_old_image_version_is_rejected();
    use super::descriptor::{NvRedirectExtentRecord, NvRedirectLatestState};
    assert_eq!(core::mem::size_of::<NvRedirectExtentRecord>(), 64);
    for state in [
        NvRedirectLatestState::NvLatestSsdUnallocated,
        NvRedirectLatestState::NvLatestSsdMapped,
        NvRedirectLatestState::SsdLatestMapped,
    ] {
        let record = NvRedirectExtentRecord::new(1, 2, 3, 4, 5, state).unwrap();
        assert_eq!(record.latest_state().unwrap(), state);
    }
}

#[ktest]
fn persistent_wal_restart_replays_repeated_keys_and_rebuilds_candidates() {
    let (image, config, pool) = restartable_pool();
    let context = InodeCowContext::create(pool.clone(), 89, 90).unwrap();
    for value in 1..=8 {
        context.update(2, 77, |bytes| bytes[0] = value).unwrap();
    }
    assert_eq!(context.wal().pending(), 8);
    drop(context);
    drop(pool);
    image.simulate_crash();
    let pool = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    let context = InodeCowContext::recover_from_catalog(pool, 89, 90).unwrap();
    let mut bytes = [0; PAGE_SIZE];
    assert!(context.read_page(2, &mut bytes).unwrap());
    assert_eq!(bytes[0], 8);
    assert_eq!(context.wal().pending(), 0);
    assert_eq!(context.wal().checkpointed_lsn(), 8);
    assert_eq!(context.flush_candidates(1).len(), 1);
}

#[ktest]
fn persistent_wal_ambiguous_append_retains_data_for_restart() {
    let (image, config, pool) = restartable_pool();
    let context = InodeCowContext::create(pool.clone(), 91, 92).unwrap();
    context.update(2, 77, |bytes| bytes[0] = 1).unwrap();
    context.set_append_fault_for_test(Some(PcFaultPoint::AfterWalAnchorSelectorPersist));
    assert!(context.update(2, 77, |bytes| bytes[0] = 2).is_err());
    assert!(context.wal().is_poisoned());
    drop(context);
    drop(pool);
    image.simulate_crash();
    let pool = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    let context = InodeCowContext::recover_from_catalog(pool, 91, 92).unwrap();
    let mut bytes = [0; PAGE_SIZE];
    assert!(context.read_page(2, &mut bytes).unwrap());
    assert_eq!(bytes[0], 2);
    assert_eq!(context.wal().checkpointed_lsn(), 2);
}

#[ktest]
fn persistent_wal_checkpoint_splits_and_preserves_all_keys() {
    let context = InodeCowContext::create(pool(), 93, 94).unwrap();
    for sequence in 0..1024 {
        let key = sequence % 100;
        context
            .update(key, 1000 + key, |bytes| bytes[0] = key as u8)
            .unwrap();
    }
    context.update(100, 1100, |bytes| bytes[0] = 100).unwrap();
    assert_eq!(context.counters().records_replayed, 1024);
    assert!(context.foreground_checkpoint_counters().btree_splits > 0);
    for key in 0..=100 {
        let mut bytes = [0; PAGE_SIZE];
        assert!(context.read_page(key, &mut bytes).unwrap());
        assert_eq!(bytes[0], key as u8);
    }
    assert_eq!(context.flush_candidates(1000).len(), 100);
}

#[ktest]
fn persistent_wal_root_split_faults_recover_from_committed_records() {
    use super::{
        data_page::DataPageState,
        index::PageKey,
        pcache_layout::{BTREE_NODE_ENTRY_CAPACITY, PersistentPageRef},
        persistent_btree::PersistentBtree,
        wal::{PersistentInodeWal, WalUpsert},
    };
    for fault in [
        PcFaultPoint::AfterRightNodePersist,
        PcFaultPoint::AfterLeftSiblingLinkPersist,
        PcFaultPoint::AfterNewRootPersist,
        PcFaultPoint::AfterRootAnchorImagePersist,
        PcFaultPoint::AfterRootAnchorPersist,
    ] {
        let (image, config, pool) = restartable_pool();
        let tree = PersistentBtree::create(pool.clone(), 95, 96).unwrap();
        let wal = PersistentInodeWal::create(pool.clone(), 95, 96, tree.root_ref(), 0).unwrap();
        for index in 0..=BTREE_NODE_ENTRY_CAPACITY {
            let page = pool.stage_data_page(&[index as u8; PAGE_SIZE]).unwrap();
            let generation = pool.data_page_seq(page).unwrap();
            pool.transition_data_page(page, DataPageState::Staged, DataPageState::NvDirty)
                .unwrap();
            pool.commit_data_page_in_owner(page, PageKey::new(95, 96, index as u64), None)
                .unwrap();
            let record = wal
                .append(
                    WalUpsert {
                        page_index: index as u64,
                        old_page: PersistentPageRef::NONE,
                        new_page: PersistentPageRef::new(page.index() as u32, generation),
                        ssd_backing_block: 1000 + index as u64,
                    },
                    None,
                )
                .unwrap()
                .record;
            if index < BTREE_NODE_ENTRY_CAPACITY {
                assert!(tree.replay_upsert(&record, None).unwrap().is_none());
            } else if matches!(
                fault,
                PcFaultPoint::AfterRootAnchorImagePersist | PcFaultPoint::AfterRootAnchorPersist
            ) {
                let update = tree.replay_upsert(&record, None).unwrap().unwrap();
                assert_eq!(
                    wal.publish_root(update, Some(fault)).unwrap_err().error(),
                    Errno::EIO
                );
            } else {
                assert_eq!(
                    tree.replay_upsert(&record, Some(fault))
                        .unwrap_err()
                        .error(),
                    Errno::EIO
                );
            }
        }
        drop(wal);
        drop(tree);
        drop(pool);
        image.simulate_crash();
        let pool = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
        let context = InodeCowContext::recover_from_catalog(pool, 95, 96).unwrap();
        assert_eq!(context.wal().pending(), 0);
        for index in 0..=BTREE_NODE_ENTRY_CAPACITY {
            let mut bytes = [0; PAGE_SIZE];
            assert!(context.read_page(index as u64, &mut bytes).unwrap());
            assert_eq!(bytes[0], index as u8);
        }
    }
}

#[ktest]
fn persistent_wal_and_soft_update_owners_recover_in_shared_pool() {
    use super::write_transaction::{
        InodeLatestCopySnapshot, bootstrap_inode_latest_copy, latest_inode_state,
    };
    let (image, config, pool) = restartable_pool();
    let context = InodeCowContext::create(pool.clone(), 101, 7).unwrap();
    context.update(0, 77, |bytes| bytes[0] = 0xa5).unwrap();
    let snapshot = InodeLatestCopySnapshot::new(1, &[], 0, 0, 0o100644, 0).unwrap();
    let latest_copy = bootstrap_inode_latest_copy(pool.clone(), 102, 7, &snapshot, None).unwrap();
    let fixed = latest_copy.inode();
    drop(context);
    drop(pool);
    image.simulate_crash();
    let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    assert_eq!(recovered.fixed_inode_ref(102, 7).unwrap(), Some(fixed));
    assert_eq!(
        latest_inode_state(&recovered, 102, 7)
            .unwrap()
            .unwrap()
            .file_size(),
        0
    );
    let context = InodeCowContext::recover_from_catalog(recovered, 101, 7).unwrap();
    let mut bytes = [0; PAGE_SIZE];
    assert!(context.read_page(0, &mut bytes).unwrap());
    assert_eq!(bytes[0], 0xa5);
}

#[ktest]
fn native_metadata_image_and_residency_preserve_separate_formats() {
    assert_eq!(size_of::<NativeMetadataImage>(), PAGE_SIZE);
    let image = NativeMetadataImage::from_bytes(&[0x5a; PAGE_SIZE]).unwrap();
    assert_eq!(image.bytes(), &[0x5a; PAGE_SIZE]);

    let reference = super::metadata::PersistentObjectRef::new(7, 3).unwrap();
    let key = NativeMetadataKey::new(41, 99);
    let residency = NativeMetadataResidencyRecord::resident(
        key,
        NativeMetadataKind::BlockBitmap,
        1,
        reference,
        image.checksum(),
    )
    .unwrap();
    assert_eq!(residency.key(), key);
    residency.validate().unwrap();
}

#[ktest]
fn rnvpce_native_metadata_residency() {
    assert_eq!(size_of::<NativeMetadataImage>(), PAGE_SIZE);

    let key = NativeMetadataKey::new(52, 700);
    let image = NativeMetadataImage::from_bytes(&[0x3c; PAGE_SIZE]).unwrap();
    let reference = super::metadata::PersistentObjectRef::new(9, 4).unwrap();
    let residency = NativeMetadataResidencyRecord::resident(
        key,
        NativeMetadataKind::InodeTable,
        1,
        reference,
        image.checksum(),
    )
    .unwrap();
    assert_eq!(residency.key(), key);
    assert_eq!(residency.image_ref(), reference);
    residency.validate().unwrap();
    let mut encoded = residency.as_bytes().to_vec();
    let reserved_state_offset = size_of::<super::metadata::PersistentMetadataHeader>() + 8 + 2;
    encoded[reserved_state_offset] = 1;
    assert!(NativeMetadataResidencyRecord::decode(&encoded).is_err());
    assert!(
        NativeMetadataResidencyRecord::resident(
            key,
            NativeMetadataKind::InodeTable,
            1,
            super::metadata::PersistentObjectRef::NONE,
            image.checksum(),
        )
        .is_err()
    );

    let (orphan_image, config, orphan_pool) = restartable_pool();
    let orphan = orphan_pool
        .persist_native_metadata_image(key, &image, None)
        .unwrap();
    drop(orphan_pool);
    orphan_image.simulate_crash();
    let recovered =
        Arc::new(Rnvpc::recover(Arc::new(orphan_image.attach()), config, None).unwrap());
    assert!(!recovered.committed_metadata_refs().contains(&orphan));
    let mut bytes = [0u8; PAGE_SIZE];
    assert_eq!(
        recovered.read_native_metadata(key, &mut bytes).unwrap(),
        NativeMetadataSource::Ssd {
            native_block: key.native_block()
        }
    );

    let mut mutation = recovered
        .acquire_native_metadata(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            &[0u8; PAGE_SIZE],
        )
        .unwrap();
    mutation.bytes_mut()[0] = 1;
    let checksum = mutation.image_checksum();
    recovered
        .publish_native_mutation(mutation, checksum)
        .unwrap();
    let writeback = recovered.capture_native_metadata_writeback(key).unwrap();

    let mut newer = recovered
        .acquire_native_metadata(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            &[0u8; PAGE_SIZE],
        )
        .unwrap();
    newer.bytes_mut()[0] = 2;
    let checksum = newer.image_checksum();
    recovered.publish_native_mutation(newer, checksum).unwrap();
    assert_eq!(
        recovered
            .remove_native_metadata_residency(key, writeback.generation())
            .unwrap_err()
            .error(),
        Errno::ESTALE
    );

    let current = recovered.capture_native_metadata_writeback(key).unwrap();
    recovered
        .remove_native_metadata_residency(key, current.generation())
        .unwrap();
    assert!(
        recovered
            .native_metadata_residency_record(key)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        recovered.read_native_metadata(key, &mut bytes).unwrap(),
        NativeMetadataSource::Ssd {
            native_block: key.native_block()
        }
    );

    let (corrupt_image, corrupt_config, corrupt_pool) = restartable_pool();
    let mut mutation = corrupt_pool
        .acquire_native_metadata(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            &[0u8; PAGE_SIZE],
        )
        .unwrap();
    mutation.bytes_mut()[7] = 0x5a;
    let checksum = mutation.image_checksum();
    corrupt_pool
        .publish_native_mutation(mutation, checksum)
        .unwrap();
    let referenced = corrupt_pool
        .native_metadata_residency_record(key)
        .unwrap()
        .unwrap()
        .image_ref();
    corrupt_pool
        .write_native_metadata_image(
            referenced,
            &NativeMetadataImage::from_bytes(&[0xa5; PAGE_SIZE]).unwrap(),
        )
        .unwrap();
    drop(corrupt_pool);
    corrupt_image.simulate_crash();
    let error = match Rnvpc::recover(Arc::new(corrupt_image.attach()), corrupt_config, None) {
        Ok(_) => panic!("corrupt referenced native image recovered successfully"),
        Err(error) => error,
    };
    assert_eq!(error.error(), Errno::EUCLEAN);
}

#[ktest]
fn native_range_write_orders_redirect_before_inode_visibility() {
    use core::cell::Cell;

    use super::native_write_transaction::{NativeRangeWritePlan, commit_native_range_write};

    let pool = pool();
    let plan = NativeRangeWritePlan::new(
        53,
        11,
        800,
        256,
        256,
        0..PAGE_SIZE as u64,
        0,
        Vec::new(),
        true,
    )
    .unwrap();
    let redirect_published = Cell::new(false);
    let committed = commit_native_range_write(
        &pool,
        &plan,
        |baseline| {
            baseline.fill(0);
            Ok(())
        },
        || {
            redirect_published.set(true);
            Ok(7u64)
        },
        |inode| {
            assert!(redirect_published.get());
            inode[0] = 0xa5;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(committed.into_redirect_result(), 7);
    let mut image = [0u8; PAGE_SIZE];
    pool.read_native_metadata(plan.inode_key(), &mut image)
        .unwrap();
    assert_eq!(image[256], 0xa5);
}

#[ktest]
fn native_range_writes_preserve_two_inode_slots_in_one_block() {
    use super::native_write_transaction::{NativeRangeWritePlan, commit_native_range_write};

    let pool = pool();
    let plans = [
        NativeRangeWritePlan::new(
            54,
            11,
            801,
            256,
            256,
            0..PAGE_SIZE as u64,
            0,
            Vec::new(),
            true,
        )
        .unwrap(),
        NativeRangeWritePlan::new(
            54,
            12,
            801,
            768,
            256,
            0..PAGE_SIZE as u64,
            0,
            Vec::new(),
            true,
        )
        .unwrap(),
    ];
    for (index, plan) in plans.iter().enumerate() {
        commit_native_range_write(
            &pool,
            plan,
            |baseline| {
                baseline.fill(0);
                Ok(())
            },
            || Ok(()),
            |inode| {
                inode[0] = [0xa5, 0x5a][index];
                Ok(())
            },
        )
        .unwrap();
    }

    let mut image = [0u8; PAGE_SIZE];
    pool.read_native_metadata(plans[0].inode_key(), &mut image)
        .unwrap();
    assert_eq!(image[256], 0xa5);
    assert_eq!(image[768], 0x5a);
}

#[ktest]
fn native_metadata_recovery_and_stale_writeback_keep_new_nvm_image() {
    let (image, config, pool) = restartable_pool();
    let key = NativeMetadataKey::new(42, 123);
    let baseline = [0u8; PAGE_SIZE];
    let mut mutation = pool
        .acquire_native_metadata(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            &baseline,
        )
        .unwrap();
    mutation.bytes_mut()[17] = 0xa5;
    let checksum = mutation.image_checksum();
    assert_eq!(pool.publish_native_mutation(mutation, checksum).unwrap(), 1);

    drop(pool);
    image.simulate_crash();
    let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    let mut bytes = [0u8; PAGE_SIZE];
    recovered.read_native_metadata(key, &mut bytes).unwrap();
    assert_eq!(bytes[17], 0xa5);

    let writeback = recovered.capture_native_metadata_writeback(key).unwrap();
    assert_eq!(writeback.generation(), 1);
    let mut mutation = recovered
        .acquire_native_metadata(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            &baseline,
        )
        .unwrap();
    mutation.bytes_mut()[17] = 0x5a;
    let checksum = mutation.image_checksum();
    assert_eq!(
        recovered
            .publish_native_mutation(mutation, checksum)
            .unwrap(),
        2
    );
    assert_eq!(
        recovered
            .remove_native_metadata_residency(key, writeback.generation())
            .unwrap_err()
            .error(),
        Errno::ESTALE
    );
    recovered.read_native_metadata(key, &mut bytes).unwrap();
    assert_eq!(bytes[17], 0x5a);
}

#[ktest]
fn native_metadata_recovery_preserves_disjoint_updates_to_one_shared_block() {
    let (image, config, pool) = restartable_pool();
    let key = NativeMetadataKey::new(44, 321);
    let baseline = [0u8; PAGE_SIZE];
    for (offset, value) in [(256usize, 0xa5), (768usize, 0x5a)] {
        let mut mutation = pool
            .acquire_native_metadata(
                key.fs_id(),
                key.native_block(),
                NativeMetadataKind::InodeTable,
                &baseline,
            )
            .unwrap();
        mutation.bytes_mut()[offset] = value;
        let checksum = mutation.image_checksum();
        pool.publish_native_mutation(mutation, checksum).unwrap();
    }

    drop(pool);
    image.simulate_crash();
    let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    let mut bytes = [0u8; PAGE_SIZE];
    recovered.read_native_metadata(key, &mut bytes).unwrap();
    assert_eq!(bytes[256], 0xa5);
    assert_eq!(bytes[768], 0x5a);
}

#[ktest]
fn native_metadata_slot_after_images_preserve_disjoint_shared_block_updates() {
    let (image, config, pool) = restartable_pool();
    let key = NativeMetadataKey::new(45, 322);
    for (offset, value) in [(256usize, 0xa5), (768usize, 0x5a)] {
        pool.mutate_native_metadata_slot_with_loader(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            offset,
            256,
            |baseline| {
                baseline.fill(0);
                Ok(())
            },
            |slot| {
                slot[0] = value;
                Ok(())
            },
        )
        .unwrap();
    }

    let stale = pool.capture_native_metadata_writeback(key).unwrap();
    pool.mutate_native_metadata_slot_with_loader(
        key.fs_id(),
        key.native_block(),
        NativeMetadataKind::InodeTable,
        256,
        256,
        |_| panic!("resident native block must not reload its SSD baseline"),
        |slot| {
            slot[1] = 0x3c;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        pool.complete_native_metadata_writeback(&stale)
            .unwrap_err()
            .error(),
        Errno::ESTALE
    );

    drop(pool);
    image.simulate_crash();
    let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
    let mut bytes = [0u8; PAGE_SIZE];
    recovered.read_native_metadata(key, &mut bytes).unwrap();
    assert_eq!(&bytes[256..258], &[0xa5, 0x3c]);
    assert_eq!(bytes[768], 0x5a);
}

#[ktest]
fn native_metadata_repeated_slot_mutation_keeps_same_nvm_object() {
    let pool = pool();
    let key = NativeMetadataKey::new(46, 323);
    let offset = 256;
    let length = 256;

    pool.mutate_native_metadata_slot_with_loader(
        key.fs_id(),
        key.native_block(),
        NativeMetadataKind::InodeTable,
        offset,
        length,
        |baseline| {
            baseline.fill(0);
            Ok(())
        },
        |slot| {
            slot[0] = 0xa5;
            Ok(())
        },
    )
    .unwrap();
    let first = pool
        .native_metadata_slot_ref_for_test(key, offset, length)
        .unwrap();

    pool.mutate_native_metadata_slot_with_loader(
        key.fs_id(),
        key.native_block(),
        NativeMetadataKind::InodeTable,
        offset,
        length,
        |_| panic!("resident native block must not reload its SSD baseline"),
        |slot| {
            slot[1] = 0x3c;
            Ok(())
        },
    )
    .unwrap();
    let second = pool
        .native_metadata_slot_ref_for_test(key, offset, length)
        .unwrap();

    assert_eq!(second, first);
    let mut bytes = [0u8; PAGE_SIZE];
    pool.read_native_metadata(key, &mut bytes).unwrap();
    assert_eq!(&bytes[offset..offset + 2], &[0xa5, 0x3c]);
}

#[ktest]
fn rnvpce_local_metadata_wal_crash() {
    for (fault, expected) in [
        (MetadataWalFaultPoint::AfterPrepare, [0x11, 0x22]),
        (MetadataWalFaultPoint::AfterTargetFragment(0), [0x11, 0x22]),
        (MetadataWalFaultPoint::AfterTargetPersist, [0x11, 0x22]),
        (MetadataWalFaultPoint::AfterCommit, [0xa5, 0x5a]),
    ] {
        let (image, config, pool) = restartable_pool();
        let key = NativeMetadataKey::new(47, 324);
        let offset = 256;
        let length = 256;
        pool.mutate_native_metadata_slot_with_loader(
            key.fs_id(),
            key.native_block(),
            NativeMetadataKind::InodeTable,
            offset,
            length,
            |baseline| {
                baseline.fill(0);
                Ok(())
            },
            |slot| {
                slot[0] = 0x11;
                slot[128] = 0x22;
                Ok(())
            },
        )
        .unwrap();

        assert_eq!(pool.metadata_wal_active_records_for_test(), 0);
        assert!(
            pool.mutate_native_metadata_slot_with_loader_fault(
                key.fs_id(),
                key.native_block(),
                NativeMetadataKind::InodeTable,
                offset,
                length,
                |_| panic!("resident native block must not reload its SSD baseline"),
                |slot| {
                    slot[0] = 0xa5;
                    slot[128] = 0x5a;
                    Ok(())
                },
                fault,
            )
            .is_err()
        );

        drop(pool);
        image.simulate_crash();
        let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
        let mut bytes = [0u8; PAGE_SIZE];
        recovered.read_native_metadata(key, &mut bytes).unwrap();
        assert_eq!([bytes[offset], bytes[offset + 128]], expected);
        let mut expected_slot = [0u8; 256];
        expected_slot[0] = expected[0];
        expected_slot[128] = expected[1];
        assert_eq!(&bytes[offset..offset + length], &expected_slot);
        assert_eq!(recovered.metadata_wal_active_records_for_test(), 0);

        // Recovery must retire the WAL record durably. Replaying recovery a
        // second time must neither roll back a committed update nor alter an
        // already restored pre-commit image.
        drop(recovered);
        image.simulate_crash();
        let recovered = Arc::new(Rnvpc::recover(Arc::new(image.attach()), config, None).unwrap());
        bytes.fill(0);
        recovered.read_native_metadata(key, &mut bytes).unwrap();
        assert_eq!(&bytes[offset..offset + length], &expected_slot);
        assert_eq!(recovered.metadata_wal_active_records_for_test(), 0);
    }
}

#[ktest]
fn rnvpce_local_metadata_wal_layout() {
    let pool = pool();
    assert_eq!(pool.metadata_wal_lane_count_for_test(), 8);
    assert_eq!(pool.metadata_wal_active_records_for_test(), 0);

    let key = NativeMetadataKey::new(48, 325);
    pool.mutate_native_metadata_slot_with_loader(
        key.fs_id(),
        key.native_block(),
        NativeMetadataKind::InodeTable,
        256,
        256,
        |baseline| {
            baseline.fill(0);
            Ok(())
        },
        |slot| {
            slot[0] = 1;
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(pool.metadata_wal_active_records_for_test(), 0);
}

#[ktest]
fn native_metadata_writeback_candidates_skip_allocation_bitmap() {
    let pool = pool();
    let fs_id = 43;
    let baseline = [0u8; PAGE_SIZE];
    for (native_block, kind) in [
        (123, NativeMetadataKind::BlockBitmap),
        (124, NativeMetadataKind::InodeTable),
    ] {
        let mut mutation = pool
            .acquire_native_metadata(fs_id, native_block, kind, &baseline)
            .unwrap();
        mutation.bytes_mut()[native_block as usize % PAGE_SIZE] = 0xa5;
        let checksum = mutation.image_checksum();
        pool.publish_native_mutation(mutation, checksum).unwrap();
    }

    assert_eq!(
        pool.native_metadata_writeback_candidates(fs_id, 32)
            .unwrap(),
        vec![NativeMetadataKey::new(fs_id, 124)]
    );
    assert!(
        pool.native_metadata_writeback_candidates(fs_id + 1, 32)
            .unwrap()
            .is_empty()
    );
}
