
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f118ae0(void)

{
  undefined4 uVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int in_ECX;
  uint uVar4;
  int iVar5;
  int iVar6;
  uint uVar7;
  undefined1 local_44 [4];
  undefined1 local_40 [4];
  undefined4 local_3c;
  undefined4 local_38 [5];
  undefined1 local_24 [4];
  undefined4 local_20;
  float local_1c;
  int local_18;
  uint local_14;
  uint local_10;
  int local_c;
  int local_8;
  
  if (((*(byte *)(in_ECX + 0x80) & 1) == 0) || (0x20 < *(uint *)(in_ECX + 0x6c))) {
    uVar4 = *(uint *)(in_ECX + 0x38);
    *(int *)(in_ECX + 0x60) = *(int *)(in_ECX + 0x60) + 1;
    local_18 = 0;
    if (uVar4 != 0) {
      local_c = 0;
      local_10 = uVar4;
      local_14 = uVar4;
      local_8 = in_ECX;
      do {
        iVar5 = *(int *)(in_ECX + 0x28) + local_c;
        iVar6 = local_c;
        uVar7 = local_10;
        if ((*(uint *)(iVar5 + 0x28) & 0x10000) != 0) {
          if ((((*(uint *)(iVar5 + 0x28) & 0x20000) != 0) && (1 < uVar4)) &&
             (*(uint *)(in_ECX + 0x60) < 0x14)) {
            local_20 = *(undefined4 *)(iVar5 + 0x14);
            uVar1 = FUN_6f10d790(local_24);
            FUN_6f03ebf0(local_44,uVar1);
            puVar2 = (undefined4 *)FUN_6f0528b0(local_40);
            puVar3 = (undefined4 *)FUN_6f0528b0(local_44);
            local_3c = *puVar3;
            local_38[0] = *puVar2;
            uVar1 = FUN_6f0527e0(local_38);
            FUN_6f0527e0(&local_3c);
            FUN_6f0529d0(uVar1);
            if (_DAT_6fbc6714 < local_1c) {
              FUN_6f114e90(0xffffffff,1,0,1);
              in_ECX = local_8;
              uVar4 = local_14;
              iVar6 = local_c;
              uVar7 = local_10;
              goto LAB_6f118c0c;
            }
          }
          iVar6 = local_c;
          uVar7 = local_10;
          local_18 = 1;
          FUN_6f119c30(iVar5);
          in_ECX = local_8;
          uVar4 = local_14;
        }
LAB_6f118c0c:
        local_c = iVar6 + 0x2c;
        local_10 = uVar7 - 1;
      } while (local_10 != 0);
      if (local_18 != 0) {
        *(undefined4 *)(in_ECX + 0x60) = 0;
      }
    }
  }
  return;
}

