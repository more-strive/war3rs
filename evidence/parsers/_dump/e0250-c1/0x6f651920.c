
uint FUN_6f651920(undefined4 *param_1,int param_2,float param_3,int *param_4,uint param_5,
                 int *param_6,int param_7,int param_8,uint param_9,uint param_10,int param_11,
                 float param_12,undefined4 *param_13,float param_14)

{
  int *piVar1;
  int *piVar2;
  undefined4 *puVar3;
  byte bVar4;
  undefined4 uVar5;
  float *pfVar6;
  int iVar7;
  undefined4 *puVar8;
  uint *puVar9;
  float *pfVar10;
  int in_ECX;
  uint uVar11;
  undefined4 *in_EDX;
  int iVar12;
  int iVar13;
  int *piVar14;
  uint uVar15;
  undefined4 uVar16;
  undefined *puVar17;
  undefined4 uVar18;
  undefined1 local_140 [16];
  undefined1 local_130 [40];
  undefined1 local_108 [20];
  undefined4 local_f4;
  undefined4 local_f0;
  float local_ec;
  undefined4 local_e8;
  undefined4 local_e4;
  uint local_e0;
  int local_dc;
  undefined4 local_d8;
  float local_d4;
  undefined4 local_d0;
  undefined4 local_cc;
  undefined4 local_c8;
  undefined4 local_c4;
  undefined4 local_c0;
  int local_bc;
  undefined1 local_b8;
  undefined1 local_b7;
  float local_b4;
  int *local_b0;
  undefined4 local_ac;
  undefined4 local_a8;
  int local_a4;
  undefined4 local_a0;
  undefined4 uStack_9c;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 local_90;
  undefined4 local_8c;
  undefined4 local_88;
  undefined4 local_84;
  uint local_80;
  undefined2 local_7c;
  int local_78;
  undefined4 local_74;
  int *local_70;
  int *local_6c;
  undefined4 *local_68;
  undefined4 *local_64;
  undefined1 local_5c [4];
  undefined4 local_58;
  undefined4 local_54;
  undefined4 local_50;
  undefined4 local_4c;
  undefined4 local_48;
  undefined4 local_44;
  undefined4 local_40 [2];
  int local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 *local_2c;
  undefined4 *local_28;
  uint local_24;
  int local_20;
  int local_1c;
  uint local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  puStack_c = &LAB_6f927ba9;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_e4 = 0;
  local_e0 = 0;
  local_dc = 0;
  local_d8 = 0;
  local_a8 = 0;
  local_ac = 0;
  uStack_94 = 0;
  uStack_98 = 0;
  uStack_9c = 0;
  local_a0 = 0;
  local_70 = (int *)0x0;
  local_68 = (undefined4 *)0x0;
  iVar13 = 0;
  local_f0 = 0;
  uVar15 = 0;
  local_f4 = 0;
  local_24 = 0;
  local_20 = 0;
  local_1c = 0;
  local_18 = 0;
  local_8 = 3;
  local_78 = DAT_6fbe4238;
  local_38 = in_ECX;
  local_28 = in_EDX;
  local_2c = (undefined4 *)FUN_6f324b90(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (local_2c != (undefined4 *)0x0) {
    local_2c[1] = local_2c[1] + 1;
  }
  if (local_68 != (undefined4 *)0x0) {
    piVar2 = local_68 + 1;
    *piVar2 = *piVar2 + -1;
    if (*piVar2 == 0) {
      (**(code **)*local_68)();
    }
  }
  local_68 = local_2c;
  FUN_6f656b50();
  puVar8 = local_68;
  if ((local_68 == (undefined4 *)0x0) && (param_14 != 0.0)) {
    uVar5 = FUN_6f6734f0();
    puVar17 = &DAT_6fbede80;
    FUN_6f0527e0(&DAT_6fbb81dc);
    FUN_6f052af0(puVar17);
    local_2c = (undefined4 *)FUN_6f20de00(&param_14,uVar5);
    if (local_2c != (undefined4 *)0x0) {
      local_2c[1] = local_2c[1] + 1;
    }
    in_ECX = local_38;
    puVar8 = local_2c;
    if (local_68 != (undefined4 *)0x0) {
      piVar2 = local_68 + 1;
      *piVar2 = *piVar2 + -1;
      if (*piVar2 == 0) {
        (**(code **)*local_68)();
        puVar8 = local_2c;
      }
    }
  }
  local_68 = puVar8;
  FUN_6f20a720();
  pfVar6 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
  param_14 = ABS(*pfVar6);
  if (DAT_6fb59468 <= param_14) {
    pfVar6 = (float *)FUN_6f0528b0(&DAT_6fbb8244);
    param_14 = ABS(*pfVar6);
    if (DAT_6fb59468 <= param_14) {
      pfVar6 = (float *)FUN_6f0528b0(&DAT_6fbb8254);
      param_14 = ABS(*pfVar6);
      local_a4 = 3 - (uint)(param_14 < DAT_6fb59468);
    }
    else {
      local_a4 = 1;
    }
  }
  else {
    local_a4 = 0;
  }
  iVar7 = FUN_6f32df80();
  if ((iVar7 != 0) && (local_68 != (undefined4 *)0x0)) {
    FUN_6f211780(local_28,param_1,local_a4);
  }
  local_2c = (undefined4 *)*local_28;
  local_14 = *param_1;
  iVar7 = FUN_6f64bb00();
  if ((((iVar7 != 0) && (in_ECX != 0x756e706c)) && (in_ECX != 0x756e7031)) && (in_ECX != 0x756e7032)
     ) {
    puVar8 = (undefined4 *)FUN_6f671db0();
    *puVar8 = FUN_6f6727a0;
    puVar8[1] = 0;
    iVar13 = local_20;
    uVar15 = local_18;
    if (param_2 == 0) {
      puVar8 = (undefined4 *)FUN_6f671db0();
      *puVar8 = FUN_6f672700;
      puVar8[1] = 0;
      iVar13 = local_20;
      uVar15 = local_18;
    }
  }
  FUN_6f677af0();
  if (DAT_6fbb81d4 < param_14) {
    uVar11 = iVar13 + 1;
    local_f4 = local_2c;
    local_f0 = local_14;
    local_e8 = 0;
    local_ec = param_14;
    if (local_24 < uVar11) {
      param_14 = (float)uVar11;
      if (uVar15 == 0) {
        uVar15 = FUN_6f64fd40(uVar11);
      }
      uVar11 = (uint)param_14;
      if ((uint)param_14 % uVar15 != 0) {
        uVar11 = (int)param_14 + (uVar15 - (uint)param_14 % uVar15);
      }
      FUN_6f676340(uVar11);
      iVar13 = local_20;
      uVar15 = local_18;
    }
    puVar8 = (undefined4 *)(local_1c + iVar13 * 8);
    iVar13 = iVar13 + 1;
    *puVar8 = FUN_6f656a90;
    puVar8[1] = &local_f4;
    local_20 = iVar13;
  }
  local_74 = *(undefined4 *)(local_78 + 0x34);
  if (param_5 == 0xffff) {
    param_5 = (uint)*(ushort *)(local_78 + 0x28);
  }
  param_14 = (float)(uint)(ushort)(1 << ((byte)param_5 & 0x1f));
  iVar7 = FUN_6f32df80();
  if (iVar7 == 0) {
    bVar4 = FUN_6f6734f0();
  }
  else {
    bVar4 = FUN_6f3328f0();
  }
  bVar4 = ~(byte)param_9 & bVar4 | (byte)param_10;
  param_9 = CONCAT31((int3)(param_9 >> 8),bVar4);
  local_14 = CONCAT31(local_14._1_3_,bVar4);
  bVar4 = FUN_6f3361c0();
  puVar8 = param_1;
  param_10 = CONCAT31(param_10._1_3_,bVar4 & ~(byte)param_11 | param_12._0_1_);
  if (local_68 == (undefined4 *)0x0) {
    if ((param_3 == 0.0) ||
       (iVar13 = FUN_6f1e7e70(*local_28,*param_1,DAT_6fbb81d4,param_14), iVar13 == 0)) {
      uVar15 = param_9;
      if (((char)param_9 == '\0') || (iVar13 = FUN_6f030e80(local_14,0), iVar13 == 0)) {
        if (((byte)param_10 == '\0') || (iVar13 = FUN_6f030e80(param_10,0), iVar13 != 0)) {
          local_c8 = *local_28;
          local_cc = *puVar8;
          local_c4 = local_cc;
          local_c0 = local_c8;
          iVar13 = FUN_6f03baf0(puVar8,local_5c,uVar15 & 0xff,2,1,0,0,0xffffffff,8,0,1);
          uVar15 = 0x44;
          if (iVar13 != 0) {
            uVar15 = 0;
          }
        }
        else {
          uVar15 = 0x44;
        }
      }
      else {
        uVar15 = 0x44;
      }
    }
    else {
      uVar15 = 0xba;
    }
    goto LAB_6f6523fd;
  }
  if (param_13 != (undefined4 *)0x0) {
    uVar11 = iVar13 + 1;
    if (local_24 < uVar11) {
      if (uVar15 == 0) {
        uVar15 = FUN_6f64fd40(uVar11);
      }
      if (uVar11 % uVar15 != 0) {
        uVar11 = uVar11 + (uVar15 - uVar11 % uVar15);
      }
      FUN_6f676340(uVar11);
      iVar13 = local_20;
      uVar15 = local_18;
    }
    puVar8 = (undefined4 *)(local_1c + iVar13 * 8);
    iVar13 = iVar13 + 1;
    *puVar8 = *param_13;
    puVar8[1] = param_13[1];
    local_20 = iVar13;
  }
  uVar11 = iVar13 + 1;
  if (local_24 < uVar11) {
    if (uVar15 == 0) {
      uVar15 = FUN_6f64fd40(uVar11);
    }
    if (uVar11 % uVar15 != 0) {
      uVar11 = uVar11 + (uVar15 - uVar11 % uVar15);
    }
    FUN_6f676340(uVar11);
    iVar13 = local_20;
  }
  puVar3 = param_1;
  puVar8 = (undefined4 *)(local_1c + iVar13 * 8);
  *puVar8 = FUN_6f671fd0;
  local_20 = iVar13 + 1;
  puVar8[1] = &local_bc;
  local_a8 = *param_1;
  local_ac = *local_28;
  puVar8 = (undefined4 *)FUN_6f211540(local_130,&local_ac,local_a4);
  local_a0 = *puVar8;
  uStack_9c = puVar8[1];
  uStack_98 = puVar8[2];
  uStack_94 = puVar8[3];
  local_4c = local_a0;
  local_48 = uStack_9c;
  local_44 = uStack_98;
  local_40[0] = uStack_94;
  pfVar6 = (float *)FUN_6f0527e0(&DAT_6fbb81e4);
  param_12 = -*pfVar6;
  puVar9 = (uint *)FUN_6f0527e0(&DAT_6fbb81e4);
  param_1 = (undefined4 *)(*puVar9 ^ 0x80000000);
  puVar8 = (undefined4 *)FUN_6f0529d0(&param_12);
  local_a0 = *puVar8;
  puVar8 = (undefined4 *)FUN_6f0529d0(&param_1);
  uStack_9c = *puVar8;
  puVar8 = (undefined4 *)FUN_6f0528b0(&param_12);
  uStack_98 = *puVar8;
  puVar8 = (undefined4 *)FUN_6f0528b0(&param_1);
  piVar2 = param_4;
  uStack_94 = *puVar8;
  local_80 = param_5;
  local_bc = param_2;
  local_b4 = param_3;
  local_b0 = param_6;
  local_90 = 0;
  local_88 = 0;
  local_8c = 0;
  local_84 = 0;
  local_7c = SUB42(param_14,0);
  if (param_4 == (int *)0x0) {
LAB_6f651fb8:
    piVar14 = (int *)0x0;
  }
  else {
    FUN_6f667470();
    (**(code **)(*piVar2 + 0x1c))();
    iVar13 = FUN_6f02fbf0();
    piVar14 = piVar2;
    if (iVar13 == 0) goto LAB_6f651fb8;
  }
  if (local_70 != piVar14) {
    if (local_70 != (int *)0x0) {
      piVar1 = local_70 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*local_70)();
      }
    }
    local_70 = piVar14;
    if ((piVar14 != (int *)0x0) && (piVar2 != (int *)0x0)) {
      piVar2[1] = piVar2[1] + 1;
    }
  }
  if (piVar2 == (int *)0x0) {
    local_6c = (int *)0x0;
  }
  else {
    local_6c = piVar2 + 0x59;
  }
  local_b7 = (byte)param_10;
  local_64 = &local_e4;
  if (param_7 == 0) {
    local_64 = (undefined4 *)0x0;
  }
  local_b8 = (undefined1)param_9;
  uVar15 = FUN_6f652470(puVar3,&local_24);
  param_10 = local_e0;
  if (((uVar15 == 0) && (param_8 != 0)) && (local_e0 != 0)) {
    iVar13 = 0;
    param_11 = 0;
    uVar15 = local_e0;
    if (local_e0 != 0) {
      uVar11 = 0;
      do {
        piVar2 = *(int **)(local_dc + uVar11 * 4);
        if (piVar2 != (int *)0x0) {
          piVar2[1] = piVar2[1] + 1;
        }
        local_8._0_1_ = 4;
        param_6 = piVar2;
        if ((piVar2 == (int *)0x0) || (iVar7 = FUN_6f037350(), uVar15 = param_10, iVar7 == 0)) {
LAB_6f6523c4:
          iVar13 = iVar13 + 1;
          local_8 = CONCAT31(local_8._1_3_,3);
          if (piVar2 != (int *)0x0) {
            piVar14 = piVar2 + 1;
            *piVar14 = *piVar14 + -1;
            iVar7 = *piVar14;
            goto joined_r0x6f6523d0;
          }
        }
        else {
          iVar12 = 0;
          if (*(int *)(iVar7 + 0xc) == 0x2b61676c) {
            iVar12 = iVar7;
          }
          if (((iVar12 == 0) || (*(int *)(iVar12 + 0x20) != 0)) ||
             ((piVar2 == param_4 ||
              ((iVar7 = FUN_6f47bea0(), uVar15 = param_10, iVar7 != 0 ||
               ((*(byte *)(piVar2 + 8) & 1) != 0)))))) goto LAB_6f6523c4;
          puVar8 = &local_c8;
          (**(code **)(*piVar2 + 0xb8))(puVar8);
          FUN_6f03b720(puVar8);
          local_58 = local_c8;
          local_54 = local_c4;
          local_50 = local_c0;
          FUN_6f03dac0(local_130);
          FUN_6f66df40(local_140,&local_4c);
          iVar7 = FUN_6f0f4b20();
          if (iVar7 == 0) {
            pfVar6 = (float *)FUN_6f0528b0(&local_48);
            param_12 = ABS(*pfVar6);
            puVar9 = (uint *)FUN_6f0528b0(local_40);
            param_13 = (undefined4 *)(*puVar9 & 0x7fffffff);
            pfVar6 = (float *)FUN_6f0528b0(&local_4c);
            param_1 = (undefined4 *)ABS(*pfVar6);
            pfVar10 = (float *)FUN_6f0528b0(&local_44);
            puVar17 = &DAT_6fbec4bc;
            local_30 = 0;
            param_3 = ABS(*pfVar10);
            local_34 = 0;
            pfVar6 = &param_12;
            if ((float)param_13 <= param_12) {
              pfVar6 = (float *)&param_13;
            }
            param_12 = *pfVar6;
            puVar8 = &param_1;
            if (ABS(*pfVar10) <= (float)param_1) {
              puVar8 = &param_3;
            }
            param_1 = (undefined4 *)*puVar8;
            local_d4 = DAT_6fbb81d4;
            local_d0 = DAT_6fbb81d8;
            FUN_6f22f6c0(&local_38,DAT_6fbc5fb0);
            FUN_6f0527e0(puVar17);
            puVar17 = &DAT_6fbec4bc;
            FUN_6f22f6c0(&local_28,DAT_6fbc5fb0);
            FUN_6f0527e0(puVar17);
            puVar8 = &DAT_6fbede70;
            (**(code **)(*piVar2 + 0x168))(local_108,&DAT_6fbede70);
            FUN_6f0529d0(puVar8);
            if ((float)param_1 <= param_12) {
              puVar8 = (undefined4 *)FUN_6f0529d0(&param_2);
              local_34 = *puVar8;
              puVar8 = &param_14;
              if ((float)param_1 == param_3) {
                FUN_6f0529d0(&param_9);
                puVar8 = (undefined4 *)FUN_6f0529d0(puVar8);
              }
              else {
                FUN_6f0528b0(&param_9);
                puVar8 = (undefined4 *)FUN_6f0528b0(puVar8);
              }
              local_30 = *puVar8;
            }
            else {
              puVar8 = (undefined4 *)FUN_6f0529d0(&param_14);
              local_30 = *puVar8;
              puVar8 = &param_2;
              if (param_12 == (float)param_13) {
                FUN_6f0529d0(&param_9);
                puVar8 = (undefined4 *)FUN_6f0529d0(puVar8);
                local_34 = *puVar8;
              }
              else {
                FUN_6f0528b0(&param_9);
                puVar8 = (undefined4 *)FUN_6f0528b0(puVar8);
                local_34 = *puVar8;
              }
            }
            iVar7 = FUN_6f680620(0xd0012,param_5,0,&local_34,&local_30);
            if (iVar7 == 0) {
              iVar7 = FUN_6f1f1bb0();
              if ((iVar7 == 0) || (*(int *)(iVar7 + 0x24) != 0xd0012)) {
                uVar18 = 1;
                uVar16 = 0;
                uVar5 = FUN_6f67e640(0,0,&local_34,&local_30,0,0);
                FUN_6f662bf0(uVar5,uVar16,uVar18);
              }
              param_11 = param_11 + 1;
            }
          }
          else {
            iVar13 = iVar13 + 1;
          }
          piVar14 = piVar2 + 1;
          *piVar14 = *piVar14 + -1;
          iVar7 = *piVar14;
          local_8 = CONCAT31(local_8._1_3_,3);
          uVar15 = param_10;
joined_r0x6f6523d0:
          if (iVar7 == 0) {
            (**(code **)*piVar2)();
            uVar15 = param_10;
          }
        }
        uVar11 = uVar11 + 1;
      } while (uVar11 < uVar15);
    }
    if (uVar15 - param_11 == iVar13) {
      uVar15 = -(uint)(param_11 != 0) & 0x45;
    }
    else {
      uVar15 = 0x44;
    }
  }
LAB_6f6523fd:
  if (local_1c != 0) {
    Ordinal_403(local_1c,s___AUPlacementTestData___6fbae508,0xfffffffe,0);
  }
  local_8._0_1_ = 5;
  if (local_68 != (undefined4 *)0x0) {
    piVar2 = local_68 + 1;
    *piVar2 = *piVar2 + -1;
    if (*piVar2 == 0) {
      (**(code **)*local_68)();
    }
  }
  local_8 = (uint)local_8._1_3_ << 8;
  if (local_70 != (int *)0x0) {
    piVar2 = local_70 + 1;
    *piVar2 = *piVar2 + -1;
    if (*piVar2 == 0) {
      (**(code **)*local_70)();
    }
  }
  local_8 = 0xffffffff;
  FUN_6f1bbf60();
  ExceptionList = local_10;
  return uVar15;
}

