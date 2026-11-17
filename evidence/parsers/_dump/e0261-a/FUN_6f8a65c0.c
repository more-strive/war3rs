
/* WARNING: Function: __alloca_probe replaced with injection: alloca_probe */

void FUN_6f8a65c0(void)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  int *piVar5;
  undefined4 *puVar6;
  int *piVar7;
  int in_ECX;
  int *piVar8;
  undefined4 uVar9;
  undefined *puVar10;
  undefined4 local_2004;
  undefined4 local_2000;
  undefined1 local_1ffc [4];
  undefined4 local_1ff8;
  undefined4 local_1ff4;
  int *local_1fec;
  undefined4 *local_1fe8;
  undefined1 local_1fe4 [4];
  int *local_1fe0;
  int *local_1fdc;
  undefined4 local_1fd8;
  int *local_1fd4;
  int *local_1fd0;
  undefined4 local_1fcc;
  undefined4 local_1fc8;
  int local_1fc4;
  int *local_1fc0;
  int *local_1fbc;
  int *local_1fb8;
  int *local_1fb4;
  int local_1fb0 [1001];
  int local_100c [1001];
  undefined4 local_68;
  undefined1 local_64 [80];
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f9420f5;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  iVar2 = FUN_6f8a9fa0(local_14);
  if (iVar2 != 0) {
    FUN_6f8a9b30(&local_1fb4);
    if ((((*(uint *)(in_ECX + 0x118) & *(uint *)(in_ECX + 0x114)) == 0xffffffff) ||
        (iVar2 = FUN_6f044150(), iVar2 == 0)) || (*(int *)(in_ECX + 0x70) == 0xd0012)) {
      if ((*(byte *)(in_ECX + 0x6c) & 2) == 0) {
        if (*(int *)(in_ECX + 0xcc) + *(int *)(in_ECX + 0xc4) < *(int *)(in_ECX + 0xbc)) {
          local_68 = 0x14;
          FUN_6f771ab4(local_64,4,0x14,&LAB_6f8a4100,FUN_6f202540);
          local_1fc4 = 0;
          local_1fb4 = (int *)0x0;
          local_100c[0] = 1000;
          local_1fb0[0] = 1000;
          local_8 = 2;
          local_1fec = (int *)Ordinal_401(0x10,"CCaptainAI.cpp",0x599,0);
          if (local_1fec == (int *)0x0) {
            local_1fec = (int *)0x0;
          }
          else {
            local_1fec[1] = 0;
            local_1fec[2] = -1;
            local_1fec[3] = -1;
            *local_1fec = (int)MovementGroup::vftable;
            local_1fec[1] = 1;
          }
          piVar5 = local_1fec;
          FUN_6f7732a0();
          local_1fd8 = *(undefined4 *)(in_ECX + 0x70);
          if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
            uVar3 = 0;
          }
          else {
            uVar3 = FUN_6f044150();
          }
          FUN_6f597800(uVar3);
          local_8 = CONCAT31(local_8._1_3_,3);
          if ((local_1fd0 != (int *)0x0) && (iVar2 = FUN_6f038ae0(), iVar2 != 0)) {
            local_1fbc = (int *)0x0;
            do {
              if ((*(byte *)(iVar2 + 0x20) & 1) == 0) {
                local_1fbc = local_1fbc + 1;
                iVar4 = FUN_6f8a50c0();
                *(int *)((int)local_100c + (int)local_1fbc) = iVar4;
                if (iVar4 != 0) {
                  if ((*(uint *)(iVar2 + 0x1a0) & *(uint *)(iVar2 + 0x19c)) == 0xffffffff) {
                    uVar3 = 0;
                  }
                  else {
                    uVar3 = FUN_6f044150();
                  }
                  FUN_6f1fdc00(uVar3);
                  local_8 = CONCAT31(local_8._1_3_,4);
                  if ((local_1fb8 == (int *)0x0) || (iVar2 = FUN_6f6690e0(), iVar2 != in_ECX)) {
                    *(undefined4 *)((int)local_1fb0 + (int)local_1fbc) = 0;
                    if (piVar5 != (int *)0x0) {
                      piVar5[1] = piVar5[1] + 1;
                    }
                    FUN_6f8a5f40(0,local_64 + local_1fc4 * 4,&local_1fc4,&local_1fb4,0,1,piVar5);
                  }
                  else {
                    *(undefined4 *)((int)local_1fb0 + (int)local_1fbc) = 1;
                  }
                  local_8 = CONCAT31(local_8._1_3_,3);
                  if (local_1fb8 != (int *)0x0) {
                    piVar5 = local_1fb8 + 1;
                    *piVar5 = *piVar5 + -1;
                    if (*piVar5 == 0) {
                      (**(code **)*local_1fb8)();
                    }
                  }
                }
              }
              if ((local_1fd0[10] & local_1fd0[9]) == 0xffffffff) {
                piVar5 = (int *)0x0;
LAB_6f8a6a2e:
                piVar8 = (int *)0x0;
              }
              else {
                piVar8 = (int *)FUN_6f044150();
                piVar5 = piVar8;
                if (piVar8 == (int *)0x0) goto LAB_6f8a6a2e;
                FUN_6f6675d0();
                (**(code **)(*piVar8 + 0x1c))();
                iVar2 = FUN_6f02fbf0();
                if (iVar2 == 0) goto LAB_6f8a6a2e;
              }
              if (local_1fd0 != piVar8) {
                if (local_1fd0 != (int *)0x0) {
                  piVar7 = local_1fd0 + 1;
                  *piVar7 = *piVar7 + -1;
                  if (*piVar7 == 0) {
                    (**(code **)*local_1fd0)();
                  }
                }
                local_1fd0 = piVar8;
                if ((piVar8 != (int *)0x0) && (piVar5 != (int *)0x0)) {
                  piVar5[1] = piVar5[1] + 1;
                }
              }
              piVar5 = local_1fec;
            } while ((local_1fd0 != (int *)0x0) &&
                    (iVar2 = FUN_6f038ae0(), piVar5 = local_1fec, iVar2 != 0));
          }
          iVar2 = FUN_6f7731f0();
          if (iVar2 == 0) {
            (**(code **)(*piVar5 + 8))();
          }
          local_1fc4 = 0;
          local_1fb4 = (int *)0x0;
          if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
            uVar3 = 0;
          }
          else {
            uVar3 = FUN_6f044150();
          }
          FUN_6f597800(uVar3);
          local_8._0_1_ = 5;
          if ((local_1fc0 != (int *)0x0) && (iVar2 = FUN_6f038ae0(), iVar2 != 0)) {
            local_1fb8 = (int *)0x0;
            iVar4 = 0;
            do {
              if ((*(byte *)(iVar2 + 0x20) & 1) == 0) {
                local_1fb8 = local_1fb8 + 1;
                if (*(int *)((int)local_100c + (int)local_1fb8) == 0) {
                  FUN_6f656750();
                  FUN_6f675d20();
                }
                else if (*(int *)((int)local_1fb0 + (int)local_1fb8) == 0) {
                  FUN_6f8a60a0(*(undefined4 *)(in_ECX + 0x68),in_ECX,&DAT_6fbb81d4,&DAT_6fbb81d4,
                               local_64 + iVar4 * 4,&local_1fc4,&local_1fb4);
                }
              }
              if ((local_1fc0[10] & local_1fc0[9]) == 0xffffffff) {
                piVar5 = (int *)0x0;
LAB_6f8a6ba1:
                piVar8 = (int *)0x0;
              }
              else {
                piVar8 = (int *)FUN_6f044150();
                piVar5 = piVar8;
                if (piVar8 == (int *)0x0) goto LAB_6f8a6ba1;
                FUN_6f6675d0();
                (**(code **)(*piVar8 + 0x1c))();
                iVar2 = FUN_6f02fbf0();
                if (iVar2 == 0) goto LAB_6f8a6ba1;
              }
              if (local_1fc0 != piVar8) {
                if (local_1fc0 != (int *)0x0) {
                  piVar7 = local_1fc0 + 1;
                  *piVar7 = *piVar7 + -1;
                  if (*piVar7 == 0) {
                    (**(code **)*local_1fc0)();
                  }
                }
                local_1fc0 = piVar8;
                if ((piVar8 != (int *)0x0) && (piVar5 != (int *)0x0)) {
                  piVar5[1] = piVar5[1] + 1;
                }
              }
            } while ((local_1fc0 != (int *)0x0) &&
                    (iVar2 = FUN_6f038ae0(), iVar4 = local_1fc4, iVar2 != 0));
          }
          if (((*(uint *)(in_ECX + 0x6c) & 0x100) == 0) &&
             (((*(uint *)(in_ECX + 0x118) & *(uint *)(in_ECX + 0x114)) == 0xffffffff ||
              (iVar2 = FUN_6f044150(), iVar2 == 0)))) {
            iVar2 = FUN_6f1c3330(*(undefined4 *)(in_ECX + 0x68));
            if ((*(uint *)(iVar2 + 0x2d8) & *(uint *)(iVar2 + 0x2d4)) == 0xffffffff) {
              iVar2 = 0;
            }
            else {
              iVar2 = FUN_6f044150();
            }
            if ((((~(*(uint *)(iVar2 + 0x2d0) >> 0xe) & 1) == 0) &&
                (((*(uint *)(iVar2 + 0x168) & *(uint *)(iVar2 + 0x164)) == 0xffffffff ||
                 (iVar4 = FUN_6f044150(), iVar4 == 0)))) &&
               (((*(uint *)(iVar2 + 0x174) & *(uint *)(iVar2 + 0x170)) == 0xffffffff ||
                (iVar2 = FUN_6f044150(), iVar2 == 0)))) {
              local_1fe0 = DAT_6fbb81d4;
              local_1fdc = DAT_6fbb81d4;
              if ((*(uint *)(in_ECX + 0xac) & *(uint *)(in_ECX + 0xb0)) == 0xffffffff) {
                uVar3 = 0;
              }
              else {
                uVar3 = FUN_6f044150();
              }
              FUN_6f597800(uVar3);
              local_8 = CONCAT31(local_8._1_3_,6);
              if (local_1fe8 != (undefined4 *)0x0) {
                piVar5 = (int *)FUN_6f038ae0();
                while (piVar5 != (int *)0x0) {
                  puVar6 = &local_1ff8;
                  (**(code **)(*piVar5 + 0xb8))(puVar6);
                  FUN_6f03b720(puVar6);
                  local_1fcc = local_1ff8;
                  local_1fc8 = local_1ff4;
                  puVar6 = (undefined4 *)FUN_6f0529d0(&local_1fcc);
                  local_1fe0 = (int *)*puVar6;
                  puVar6 = (undefined4 *)FUN_6f0529d0(&local_1fc8);
                  local_1fdc = (int *)*puVar6;
                  if ((local_1fe8[10] & local_1fe8[9]) == 0xffffffff) {
                    uVar3 = 0;
                  }
                  else {
                    uVar3 = FUN_6f044150();
                  }
                  FUN_6f5a41e0(uVar3);
                  if (local_1fe8 == (undefined4 *)0x0) break;
                  piVar5 = (int *)FUN_6f038ae0();
                }
              }
              FUN_6f053b90();
              puVar6 = (undefined4 *)FUN_6f052af0(local_1ffc);
              local_1fe0 = (int *)*puVar6;
              puVar6 = (undefined4 *)FUN_6f052af0(local_1ffc);
              piVar5 = (int *)0x0;
              local_1fdc = (int *)*puVar6;
              local_1fb8 = DAT_6fbb81d4;
              if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
                uVar3 = 0;
              }
              else {
                uVar3 = FUN_6f044150();
              }
              FUN_6f597800(uVar3);
              local_8._0_1_ = 7;
              piVar8 = local_1fb4;
              if ((local_1fd4 != (int *)0x0) &&
                 (piVar7 = (int *)FUN_6f038ae0(), piVar8 = local_1fb4, piVar7 != (int *)0x0)) {
                piVar5 = (int *)0x0;
                do {
                  puVar6 = &local_1ff8;
                  (**(code **)(*piVar7 + 0xb8))(puVar6);
                  FUN_6f03b720(puVar6);
                  local_1fcc = local_1ff8;
                  local_1fc8 = local_1ff4;
                  puVar6 = (undefined4 *)FUN_6f0528b0(&local_1fe0);
                  local_1fcc = *puVar6;
                  puVar6 = (undefined4 *)FUN_6f0528b0(&local_1fdc);
                  local_1fc8 = *puVar6;
                  uVar3 = FUN_6f0527e0(&local_1fc8);
                  FUN_6f0527e0(&local_1fcc);
                  FUN_6f0529d0(uVar3);
                  if ((piVar5 == (int *)0x0) || ((float)local_1fb4 < (float)local_1fb8)) {
                    local_1fb8 = local_1fb4;
                    piVar5 = piVar7;
                  }
                  if ((local_1fd4[10] & local_1fd4[9]) == 0xffffffff) {
                    piVar8 = (int *)0x0;
LAB_6f8a6f59:
                    piVar7 = (int *)0x0;
                  }
                  else {
                    piVar7 = (int *)FUN_6f044150();
                    piVar8 = piVar7;
                    if (piVar7 == (int *)0x0) goto LAB_6f8a6f59;
                    FUN_6f6675d0();
                    (**(code **)(*piVar7 + 0x1c))();
                    iVar2 = FUN_6f02fbf0();
                    if (iVar2 == 0) goto LAB_6f8a6f59;
                  }
                  if (local_1fd4 != piVar7) {
                    if (local_1fd4 != (int *)0x0) {
                      piVar1 = local_1fd4 + 1;
                      *piVar1 = *piVar1 + -1;
                      if (*piVar1 == 0) {
                        (**(code **)*local_1fd4)();
                      }
                    }
                    local_1fd4 = piVar7;
                    if ((piVar7 != (int *)0x0) && (piVar8 != (int *)0x0)) {
                      piVar8[1] = piVar8[1] + 1;
                    }
                  }
                  piVar8 = piVar5;
                } while ((local_1fd4 != (int *)0x0) &&
                        (piVar7 = (int *)FUN_6f038ae0(), piVar7 != (int *)0x0));
              }
              local_1fb4 = piVar8;
              puVar6 = &local_1ff8;
              (**(code **)(*piVar5 + 0xb8))(puVar6);
              FUN_6f03b720(puVar6);
              local_2004 = local_1ff8;
              local_2000 = local_1ff4;
              FUN_6f635de0(&local_2004,&local_2000,1,1,0xffffffff,0,0,0,0,0xffffffff,0);
              FUN_6f8ac510();
              local_1fd8 = *(undefined4 *)(in_ECX + 0x60);
              local_1fc4 = *(int *)(in_ECX + 0x58);
              puVar10 = &DAT_6fbf190c;
              uVar9 = 1;
              uVar3 = FUN_6f8a9b30(local_1fe4);
              FUN_6f03e790(&local_1fc4,&local_1fd8,0xd0196,0xd0198,in_ECX,uVar3,uVar9,puVar10);
              local_8._0_1_ = 6;
              if (local_1fd4 != (int *)0x0) {
                piVar5 = local_1fd4 + 1;
                *piVar5 = *piVar5 + -1;
                if (*piVar5 == 0) {
                  (**(code **)*local_1fd4)();
                }
              }
              local_8._0_1_ = 5;
              if (local_1fe8 != (undefined4 *)0x0) {
                piVar5 = local_1fe8 + 1;
                *piVar5 = *piVar5 + -1;
                if (*piVar5 == 0) {
                  (**(code **)*local_1fe8)();
                }
              }
            }
          }
          local_8._0_1_ = 3;
          if (local_1fc0 != (int *)0x0) {
            piVar5 = local_1fc0 + 1;
            *piVar5 = *piVar5 + -1;
            if (*piVar5 == 0) {
              (**(code **)*local_1fc0)();
            }
          }
          local_8._0_1_ = 2;
          if (local_1fd0 != (int *)0x0) {
            piVar5 = local_1fd0 + 1;
            *piVar5 = *piVar5 + -1;
            if (*piVar5 == 0) {
              (**(code **)*local_1fd0)();
            }
          }
          local_8 = CONCAT31(local_8._1_3_,1);
          if (local_1fec != (int *)0x0) {
            piVar5 = local_1fec + 1;
            *piVar5 = *piVar5 + -1;
            if (*piVar5 == 0) {
              (**(code **)*local_1fec)();
            }
          }
          local_8 = 0xffffffff;
          _eh_vector_destructor_iterator_(local_64,4,0x14,FUN_6f202540);
        }
        else {
          local_1fb4 = *(int **)(in_ECX + 0x60);
          local_1fb8 = *(int **)(in_ECX + 0x58);
          FUN_6f8a76c0(*(undefined4 *)(in_ECX + 0x70),&local_1fb8,&local_1fb4);
        }
      }
      else {
        if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
          uVar3 = 0;
        }
        else {
          uVar3 = FUN_6f044150();
        }
        FUN_6f597800(uVar3);
        local_8 = 0;
        if (local_1fbc != (int *)0x0) {
          iVar2 = FUN_6f038ae0();
          while (iVar2 != 0) {
            iVar4 = FUN_6f46f440(0x42544c46,1,0,1,1);
            if (iVar4 == 0) {
              local_1fb4 = *(int **)(in_ECX + 0x104);
              local_1fb8 = *(int **)(in_ECX + 0xfc);
              FUN_6f8ad6e0(iVar2,0xd0012,0,&local_1fb8,&local_1fb4);
            }
            if ((local_1fbc[10] & local_1fbc[9]) == 0xffffffff) {
              piVar5 = (int *)0x0;
LAB_6f8a675b:
              piVar8 = (int *)0x0;
            }
            else {
              piVar8 = (int *)FUN_6f044150();
              piVar5 = piVar8;
              if (piVar8 == (int *)0x0) goto LAB_6f8a675b;
              FUN_6f6675d0();
              (**(code **)(*piVar8 + 0x1c))();
              iVar2 = FUN_6f02fbf0();
              if (iVar2 == 0) goto LAB_6f8a675b;
            }
            if (local_1fbc != piVar8) {
              if (local_1fbc != (int *)0x0) {
                piVar7 = local_1fbc + 1;
                *piVar7 = *piVar7 + -1;
                if (*piVar7 == 0) {
                  (**(code **)*local_1fbc)();
                }
              }
              local_1fbc = piVar8;
              if ((piVar8 != (int *)0x0) && (piVar5 != (int *)0x0)) {
                piVar5[1] = piVar5[1] + 1;
              }
            }
            if (local_1fbc == (int *)0x0) break;
            iVar2 = FUN_6f038ae0();
          }
        }
        local_8 = 0xffffffff;
        if (local_1fbc != (int *)0x0) {
          piVar5 = local_1fbc + 1;
          *piVar5 = *piVar5 + -1;
          if (*piVar5 == 0) {
            (**(code **)*local_1fbc)();
          }
        }
      }
    }
    else if ((*(uint *)(in_ECX + 0x118) & *(uint *)(in_ECX + 0x114)) == 0xffffffff) {
      FUN_6f8a85a0(0);
    }
    else {
      uVar3 = FUN_6f044150();
      FUN_6f8a85a0(uVar3);
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

